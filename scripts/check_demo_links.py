#!/usr/bin/env python3
"""Vérifie les adresses de demo-app sur un serveur déjà lancé.

  1. les redirections et les 404 liées à la langue
  2. chaque page du sitemap
  3. chaque lien interne, en partant de /fr et de /en
  4. les hreflang et le bouton FR/EN de chaque page visitée

Seulement des GET ; l'admin et la déconnexion ne sont pas visités.
Sort avec le code 1 si une réponse n'est pas celle attendue.

Usage :
  python3 scripts/check_demo_links.py
  python3 scripts/check_demo_links.py http://127.0.0.1:3000
"""

import re
import sys
from collections import Counter
from html.parser import HTMLParser
from http.client import HTTPConnection
from pathlib import Path
from urllib.parse import parse_qs, urldefrag, urljoin, urlsplit

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:3000").rstrip("/")
PUBLIC = "https://runique.io"
SITEMAP = Path(__file__).resolve().parent.parent / "demo-app" / "sitemap.xml"
SKIPPED = ("/admin", "/logout", "/static", "/media", "/runique")
# Pages qui montrent une erreur : ce statut est leur réponse normale.
EXPECTED = {"/erreurs/404": 404, "/erreurs/500": 500, "/erreurs/429": 429}

# (adresse, cookie lang, Accept-Language, statut, Location)
CASES = [
    ("/", None, "fr", 307, "/fr"),
    ("/", None, "en", 307, "/en"),
    ("/", None, "de", 307, "/fr"),
    ("/", "en", "fr", 307, "/en"),
    ("/", "de", "en", 307, "/en"),
    ("/cours", "en", "fr", 307, "/cours/en"),
    ("/cours/serde", "fr", "en", 307, "/cours/fr/serde"),
    ("/cours/serde", "en", "fr", 307, "/cours/en/serde"),
    ("/cours/filtre-admin", "en", "fr", 307, "/cours/en/filtre-admin"),
    ("/cours/fr", None, "en", 200, None),
    ("/cours/inconnu", None, "fr", 404, None),
    ("/readme/fr", "en", "en", 200, None),
    ("/readme/en", "fr", "fr", 200, None),
    ("/readme/de", None, "fr", 404, None),
    ("/ai-usage/fr", None, "fr", 200, None),
    ("/ai-usage/en", None, "fr", 200, None),
    ("/ai-usage/de", None, "fr", 404, None),
    ("/docs/fr", None, "en", 200, None),
    ("/docs/en", None, "fr", 200, None),
    ("/docs/de", None, "fr", 404, None),
    ("/docs/fr/orm/requetes", None, "fr", 200, None),
    ("/docs/en/orm/queries", None, "fr", 200, None),
    ("/docs/en/orm/requetes", None, "fr", 404, None),
    ("/docs/fr/configuration/typescript", None, "fr", 308, "/docs/fr/configuration/subprocess"),
    ("/docs/en/configuration/typescript", None, "fr", 308, "/docs/en/configuration/subprocess"),
    ("/lang/en?next=/docs/fr/orm/requetes", None, "fr", 303, "/docs/en/orm/queries"),
    ("/lang/fr?next=/docs/en/orm/queries", None, "fr", 303, "/docs/fr/orm/requetes"),
    ("/lang/en?next=/docs/fr/orm/manager", None, "fr", 303, "/docs/en/orm/manager"),
    ("/lang/en?next=/docs/fr/orm", None, "fr", 303, "/docs/en/orm"),
    ("/lang/en?next=/cours/fr/serde", None, "fr", 303, "/cours/en/serde"),
    ("/lang/en?next=/readme/fr", None, "fr", 303, "/readme/en"),
    ("/lang/en?next=/fr", None, "fr", 303, "/en"),
    ("/lang/en?next=//evil.example", None, "fr", 303, "/"),
    ("/lang/de", None, "fr", 404, None),
]

errors = []


def error(message):
    if message not in errors:
        errors.append(message)


class Page(HTMLParser):
    def __init__(self, html):
        super().__init__()
        self.links, self.alternates, self.lang, self.switch = [], [], None, None
        self.feed(html)

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        href = attrs.get("href")
        if tag == "html":
            self.lang = attrs.get("lang")
        elif tag == "link" and "hreflang" in attrs:
            self.alternates.append((attrs["hreflang"], href))
        elif tag == "a" and href:
            if href.startswith("/lang/"):
                self.switch = href
            else:
                self.links.append(href)


connection = None


def get(path, cookie=None, accept="fr"):
    """(statut, Location, type, corps), sans suivre les redirections."""
    global connection
    headers = {"Accept-Language": accept, "User-Agent": "Mozilla/5.0 check_demo_links"}
    if cookie:
        headers["Cookie"] = f"lang={cookie}"
    for attempt in (1, 2):
        if connection is None:
            connection = HTTPConnection(urlsplit(BASE).netloc, timeout=30)
        try:
            connection.request("GET", path, headers=headers)
            response = connection.getresponse()
            body = response.read().decode("utf-8", "replace")
            kind = response.getheader("content-type", "")
            return response.status, response.getheader("location"), kind, body
        except OSError as failure:
            connection.close()
            connection = None
            if attempt == 2:
                sys.exit(f"{BASE} ne répond pas ({path}) : {failure}")
        except Exception:
            # Connexion gardée ouverte puis fermée par le serveur : une reprise.
            connection.close()
            connection = None
            if attempt == 2:
                raise


def local(url):
    return url[len(PUBLIC):] or "/" if url.startswith(PUBLIC) else url


def check_cases():
    for path, cookie, accept, status, location in CASES:
        got_status, got_location, _, _ = get(path, cookie, accept)
        if (got_status, got_location) != (status, location):
            error(
                f"[langue] {path} (cookie={cookie}, navigateur={accept}) : "
                f"{got_status} {got_location or ''}, attendu {status} {location or ''}"
            )


def check_sitemap():
    paths = [local(u) for u in re.findall(r"<loc>([^<]+)</loc>", SITEMAP.read_text())]
    for path in paths:
        status, location, _, _ = get(path)
        if status != 200:
            error(f"[sitemap] {path} : {status} {location or ''}")
    return len(paths)


def check_languages(path, page, lang):
    """Les hreflang d'une page dont l'adresse porte la langue, et son bouton."""
    names = [name for name, _ in page.alternates]
    in_address = any(part in ("fr", "en") for part in path.split("/")[1:3])
    other = "en" if lang == "fr" else "fr"
    if not in_address:
        if names:
            error(f"[hreflang] {path} : présents sans langue dans l'adresse")
        return
    if sorted(names) != ["en", "fr", "x-default"]:
        error(f"[hreflang] {path} : {names}, attendu fr, en et x-default une fois")
        return
    targets = {name: local(url) for name, url in page.alternates}
    if targets[lang] != path:
        error(f"[hreflang] {path} : hreflang={lang} mène à {targets[lang]}")
    if targets["x-default"] != targets["fr"]:
        error(f"[hreflang] {path} : x-default mène à {targets['x-default']}")
    status, _, _, body = get(targets[other], other, other)
    if status != 200:
        error(f"[hreflang] {path} : {targets[other]} répond {status}")
    else:
        back = {name: local(url) for name, url in Page(body).alternates}
        if back.get(lang) != path:
            error(f"[hreflang] {targets[other]} ne renvoie pas à {path}")
    if page.switch:
        status, location, _, _ = get(page.switch, lang, lang)
        if status != 303 or location != targets[other]:
            error(f"[bouton] {path} : {status} {location}, attendu {targets[other]}")


def crawl(lang):
    """Suit chaque lien interne avec le cookie `lang`."""
    todo, seen, count = [(f"/{lang}", "départ")], set(), Counter()
    while todo:
        address, origin = todo.pop()
        if address in seen:
            continue
        seen.add(address)
        status, location, kind, body = get(address, lang, lang)
        path = urlsplit(address).path
        count[status] += 1
        if status in (301, 302, 303, 307, 308) and location:
            todo.append((urldefrag(urljoin(address, location))[0], address))
            continue
        if status != EXPECTED.get(path, 200):
            error(f"[lien {lang}] {address} : {status}, lien trouvé sur {origin}")
            continue
        if status != 200 or "text/html" not in kind:
            continue
        page = Page(body)
        written = next((p for p in path.split("/")[1:3] if p in ("fr", "en")), lang)
        if page.lang and page.lang != written:
            error(f"[langue] {path} : <html lang={page.lang}>, attendu {written}")
        if page.switch:
            asked = parse_qs(urlsplit(page.switch).query).get("next", [None])[0]
            if asked != path:
                error(f"[bouton] {path} : next={asked}")
        check_languages(path, page, written)
        for link in page.links:
            target = urldefrag(urljoin(address, local(link)))[0]
            if target.startswith("/") and not target.startswith("//"):
                if not target.startswith(SKIPPED):
                    todo.append((target, address))
    return len(seen), count


def main():
    check_cases()
    print(f"cas de langue : {len(CASES)}")
    print(f"sitemap       : {check_sitemap()} adresses")
    for lang in ("fr", "en"):
        total, count = crawl(lang)
        detail = ", ".join(f"{n} × {s}" for s, n in sorted(count.items()))
        print(f"liens {lang}      : {total} adresses ({detail})")
    print(f"\n{len(errors)} erreur(s)" if errors else "\nTout est conforme.")
    for message in errors:
        print(" -", message)
    sys.exit(bool(errors))


main()
