# CSRF Protection

## How it works

- Token generated **automatically** for each session
- A visitor without a cookie only gets a session on a page that hands it the token (see "When the session is opened"): a page without a form sets no cookie
- **Session-side synchronizer token** pattern: the token is stored server-side in the session, exposed only through a hidden field or the `X-CSRF-Token` header, with no separate JS-readable cookie (the session cookie itself is `HttpOnly`)
- Verified on POST, PUT, PATCH, DELETE requests
- Ignored on GET and HEAD; required on every other method (POST, PUT, PATCH, DELETE, but also OPTIONS and TRACE). With `with_cors`, every OPTIONS request gets the CORS response directly (slot 8) and reaches neither CSRF nor the handler

---

## When the session is opened

The token lives in the session, but a session is only opened when there is something to put in it. For a visitor without a cookie, the page that hands it the token is the one that opens it.

| Situation | Effect |
| --- | --- |
| No cookie, page without a form | no session, no cookie, no `X-CSRF-Token` header |
| No cookie, page with a form | session opened, token kept in it, cookie set |
| Cookie of an existing session | the session is reused; the token is kept, or added when missing |
| Cookie of an expired or unknown session | like a visitor without a cookie |
| Signed-in user | unchanged: the session already exists |

The token is "handed out" when it leaves for the browser:

- a Runique form (`request.form("name")`);
- `{% csrf %}`, the `csrf_field` filter, the `csrf_token()` function;
- `{{ csrf_token }}` written in a page rendered by `request.render()` (for example `<meta name="csrf-token" content="{{ csrf_token }}">`);
- `masked()` on the token, in a handler (`request.csrf_token.masked()`, or `Extension<CsrfToken>`): this is how to give it in a JSON response.

A write refused (403) to a visitor without a session opens none either.

Two cases are not seen, and the form is then refused when sent (never wrongly accepted): an HTML page rendered without `request.render()` (a direct call to Tera) that writes `{{ csrf_token }}` or `{% csrf %}`, and a token masked in a task started by `tokio::spawn`. In those cases, call `request.csrf_token.masked()` in the handler.

---

## In Runique forms

A form built with `RuniqueForm` already carries the token. `{% form.xxx %}` places it on the page. There is no need to add `{% csrf %}`.

## Where the token is checked

`{% csrf %}` only places the token on the form, in a hidden `csrf_token` field. It checks nothing.

The check happens in `request.form("name")`. Without a valid token, the form is invalid and `save()` does not run. That is the path of every `RuniqueForm`.

The middleware reads the `X-CSRF-Token` header. A JSON body without that header is refused (403). For `application/x-www-form-urlencoded` and `multipart/form-data`, it lets the body through: the field is read by `request.form("name")`.

A handler that reads the body and writes without `request.form("name")` does not get that check, even when `{% csrf %}` is on the page. The session cookie is `SameSite=Strict`.

---

## In manual HTML forms

The tag places the token. The handler has to call `request.form("name")` to check it.

```html
<form method="post" action="/submit">
    {% csrf %}
    <input type="text" name="data">
    <button type="submit">Send</button>
</form>
```

---

## For AJAX requests

```javascript
const csrfToken = document.querySelector('[name="csrf_token"]').value;

fetch('/api/endpoint', {
    method: 'POST',
    headers: {
        'Content-Type': 'application/json',
        'X-CSRF-Token': csrfToken
    },
    body: JSON.stringify(data)
});
```

A page **without a form** that sends `fetch` requests takes the token from a `<meta>` tag: writing it in the page is enough to open the session.

```html
<meta name="csrf-token" content="{{ csrf_token }}">
```

---

## Token expiry & automatic refresh

The CSRF token lives in the session. **Anonymous** sessions (visitor not logged in) expire
by default after **5 minutes of inactivity** (`with_anonymous_session_duration`, see
[Sessions](/docs/en/middleware/sessions)): a tab left open longer on a public form
(`/login`, `/register`, etc.) then carries a stale token by the time it's submitted.

Runique handles this at two levels:

- **Explicit message**: a CSRF failure sets a global error on the form (i18n key
  `csrf.invalid_or_missing`), rendered via `{% messages %}`, never a silent failure.
- **Refresh before submission**: `js/csrf.js` intercepts every submission of a form
  carrying a `csrf_token` field, does a lightweight GET to the current page to fetch a
  fresh token (the response of a page that hands the token out carries an `X-CSRF-Token` header), updates the field, then
  submits. This works even if the session fully expired (the server issues a new one).
  The user never loses what they typed, and only sees the CSRF failure if the network is
  down at the moment of submission.
  A form stopped by `preventDefault()` (sent by `fetch`, a check, a confirmation) is never sent
  again by this script.

Runique **adds this script itself**: `request.render()` inserts a single tag before `</body>`, with the request's CSP nonce, into every page that carries a CSRF field, whatever wrote it (a Runique form, `{% csrf %}`, the `csrf_field` filter or the `csrf_token` function). A page with several forms gets one tag. Nothing is added to a page without a CSRF field, to a page already loading `js/csrf.js`, or to a fragment without `</body>` (HTMX response).

Only a page **without a form** that sends `fetch` POSTs, or an HTML response built without `request.render()`, has to include it itself:

```html
<script {% csp %} src="{% runique_static "js/csrf.js" %}" defer></script>
```

---

## Exempt paths (webhooks, APIs)

Some endpoints receive POST requests without a CSRF token: Stripe webhooks, third-party callbacks, JSON APIs called by other servers.
Use `.csrf_exempt()` to bypass CSRF validation on specific paths:

```rust
.middleware(|m| {
    m.csrf_exempt(vec!["/webhook/stripe", "/api/callback"])
})
```

CSRF is always on. There is no `.with_csrf()` method to call, only the exemption.

**A POST action with no form** (sign-out, a "delete" button) checks the token itself, computed when `Request` is extracted:

```rust
pub async fn logout_view(request: Request) -> AppResult<Response> {
    if !request.prisme.csrf_valid {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    logout(&request.session, None).await?;
    Ok(Redirect::to("/").into_response())
}
```

A native Axum extractor (`Form<T>`, `Json<T>` without the header, `Multipart`) doesn't go through that check: a route using one to write must check the token itself; refusing forms from another site (“Forms sent from another site”, below) doesn't replace it.

A path written as it is exempts only itself: `/webhook/stripe` does not exempt `/webhook/stripe/sub`. For a path that holds an identifier, the syntax of the routes is accepted:

| Pattern | Exempts | Doesn't exempt |
| --- | --- | --- |
| `/votes/{site_id}` | `/votes/42` | `/votes`, `/votes/42/secret` |
| `/hooks/{*path}` | `/hooks/a`, `/hooks/a/b` | `/hooks` |

A path with a `.` or `..` segment is never exempted by a pattern. Every path described loses its check: keep the pattern as narrow as possible.

> After exempting a path, verify the request authenticity by other means in your handler
> (e.g. `Stripe-Signature` HMAC-SHA256 for Stripe webhooks).

`csrf_exempt()` only skips *validation*: the CSRF token stays available (and kept in the session as soon as it is handed out), so a handler on an exempt path can still use `Request`/`RuniqueContext` normally (session, template context, …) alongside its own verification logic.

---

## Forms sent from another site

Always on, nothing to configure. A handler reading its form with an Axum extractor (`Form<T>`, `Multipart`) instead of `request.form("name")` doesn't check the token: this check covers it too.

The middleware refuses (403) a form sent from a page of **another site** or of a **subdomain**, before the handler. It knows from the `Sec-Fetch-Site` header, set by the browser: a page can neither write nor remove it.

| Request | Effect |
| --- | --- |
| Form sent from your site (`same-origin`) | goes through, the token is checked as before |
| Form sent from another site (`cross-site`) or a subdomain (`same-site`) | **403** |
| No `Sec-Fetch-Site` header (old browser, curl, tests) | goes through, left to the token |
| With the `X-CSRF-Token` header | decided by that header, as before |
| GET, HEAD | never checked |
| Path in `csrf_exempt()` | not checked |

Runique's forms and the admin are sent from your site: they don't change. A Runique form posted from another site was already refused by its token (page shown again with the error); it now gets a 403 earlier, nothing written either way.

It doesn't replace the token: browsers only send this header over HTTPS and on localhost, and a client without it is stopped by the token alone.

Two ways out, depending on who sends the request:

- A third party posting a form to you (a payment provider's return) goes in `csrf_exempt()`, with its own verification.
- A page of one of your subdomains writing to this site sends the token in the `X-CSRF-Token` header (`fetch`). A plain HTML form can't set a header: either it goes through `fetch`, or its path goes in `csrf_exempt()`.

---

## See also

| Section | Description |
| --- | --- |
| [CSP & headers](/docs/en/middleware/csp) | Content Security Policy |
| [Builder](/docs/en/middleware/builder) | Builder configuration |

## Back to summary

- [Middleware & Security](/docs/en/middleware)
