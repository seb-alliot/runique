/**
 * Runique captcha: shows the puzzle, sends the position chosen, keeps the id of
 * the solved challenge in the form. The server alone knows the solution.
 * Triggered by data-captcha attributes, safe for CSP (no inline JS, canvases
 * rather than data: images, Web Audio rather than a blob: address).
 */
(function () {
    function csrfInputs() {
        return document.querySelectorAll('input[name="csrf_token"]');
    }

    // The page's own address answers with a token of the current session, for
    // a tab left open longer than its session.
    async function renewToken() {
        var response = await fetch(window.location.href);
        var token = response.headers.get('X-CSRF-Token');
        if (token) csrfInputs().forEach(function (input) { input.value = token; });
    }

    function send(url, body) {
        var input = csrfInputs()[0];
        return fetch(url, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                'X-CSRF-Token': input ? input.value : ''
            },
            body: JSON.stringify(body)
        });
    }

    async function post(url, body) {
        var response = await send(url, body);
        if (response.status === 403) {
            await renewToken();
            response = await send(url, body);
        }
        if (!response.ok) throw new Error('captcha: ' + response.status);
        return response.json();
    }

    function decode(base64) {
        return Uint8Array.from(atob(base64), function (c) { return c.charCodeAt(0); });
    }

    async function paint(canvas, base64) {
        var bytes = decode(base64);
        var bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
        canvas.width = bitmap.width;
        canvas.height = bitmap.height;
        canvas.getContext('2d').drawImage(bitmap, 0, 0);
    }

    function initCaptcha(box) {
        // Every captcha brings this script, so it can run several times on a
        // page: each one is only set up once.
        if (box.runiqueCaptcha) return;
        box.runiqueCaptcha = true;

        var find = function (name) { return box.querySelector('[data-captcha-' + name + ']'); };
        var value = find('value');
        var image = find('image');
        var piece = find('piece');
        var rangeX = find('x');
        var rangeY = find('y');
        var check = find('check');
        var renew = find('renew');
        var status = find('status');
        var openSound = find('sound');
        var listen = find('listen');
        var code = find('code');
        var checkCode = find('check-code');
        var back = find('back');
        var kind = box.dataset.captcha;
        var url = box.dataset.captchaUrl;
        var puzzle = null;
        var sound = null;
        var audio = null;
        var playing = null;
        var busy = false;

        function say(text, state) {
            status.textContent = text;
            box.classList.toggle('is-solved', state === 'solved');
            box.classList.toggle('is-refused', state === 'refused');
        }

        function setBusy(now) {
            busy = now;
            [rangeX, rangeY, check].forEach(function (control) {
                if (control) control.disabled = now || !puzzle;
            });
            renew.disabled = now;
            openSound.disabled = now;
            back.disabled = now;
            [listen, code, checkCode].forEach(function (control) {
                control.disabled = now || !sound;
            });
        }

        function show() {
            var x = kind === 'rotate' ? puzzle.start.x : Number(rangeX.value);
            var y = rangeY ? Number(rangeY.value) : puzzle.start.y;
            piece.style.left = (x / puzzle.width * 100) + '%';
            piece.style.top = (y / puzzle.height * 100) + '%';
            piece.style.transform = kind === 'rotate' ? 'rotate(' + rangeX.value + 'deg)' : '';
        }

        async function load() {
            puzzle = null;
            value.value = '';
            setBusy(true);
            try {
                var next = await post(url, { kind: kind });
                await Promise.all([paint(image, next.image), paint(piece, next.piece)]);
                puzzle = next;
                piece.style.width = (next.piece_size / next.width * 100) + '%';
                rangeX.max = kind === 'rotate' ? 359 : next.width - next.piece_size;
                rangeX.value = kind === 'rotate' ? 0 : next.start.x;
                if (rangeY) {
                    rangeY.max = next.height - next.piece_size;
                    rangeY.value = next.start.y;
                }
                show();
            } catch (_) {
                say(box.dataset.textUnavailable, 'refused');
            }
            setBusy(false);
        }

        // Sends an answer; `renewAll` brings another challenge when it is wrong.
        async function submit(answer, failed, renewAll) {
            setBusy(true);
            var verdict;
            try {
                verdict = await post(url + '/answer', answer);
            } catch (_) {
                say(box.dataset.textUnavailable, 'refused');
                setBusy(false);
                return;
            }
            if (verdict.solved) {
                value.value = answer.id;
                say(box.dataset.textSolved, 'solved');
                // The control just used is gone: the focus goes to the verdict.
                status.focus({ preventScroll: true });
            } else {
                say(failed, 'refused');
                await renewAll();
            }
        }

        async function verify() {
            if (busy || !puzzle) return;
            await submit({
                id: puzzle.id,
                x: Number(rangeX.value),
                y: rangeY ? Number(rangeY.value) : 0
            }, box.dataset.textFailed, load);
        }

        function silence() {
            if (playing) playing.stop();
            playing = null;
        }

        async function loadSound() {
            silence();
            sound = null;
            value.value = '';
            code.value = '';
            setBusy(true);
            try {
                var next = await post(url + '/sound', { kind: kind });
                audio = audio || new AudioContext();
                next.buffer = await audio.decodeAudioData(decode(next.sound).buffer);
                sound = next;
            } catch (_) {
                say(box.dataset.textUnavailable, 'refused');
            }
            setBusy(false);
            // Not played at once: a screen reader is reading the instructions.
            (sound ? listen : back).focus();
        }

        async function play() {
            if (!sound) return;
            silence();
            await audio.resume();
            playing = audio.createBufferSource();
            playing.buffer = sound.buffer;
            playing.connect(audio.destination);
            playing.start();
            code.focus();
        }

        async function verifyCode() {
            if (busy || !sound || !code.value.trim()) return;
            silence();
            await submit(
                { id: sound.id, code: code.value },
                box.dataset.textSoundFailed,
                loadSound
            );
        }

        // Released by the pointer, the slider answers at once. The keyboard
        // changes it at each press: there, Enter or the button answers.
        var byKeyboard = false;
        [rangeX, rangeY].forEach(function (range) {
            if (!range) return;
            range.addEventListener('input', function () { if (puzzle) show(); });
            range.addEventListener('pointerdown', function () { byKeyboard = false; });
            range.addEventListener('keydown', function (e) {
                byKeyboard = true;
                if (e.key === 'Enter') {
                    e.preventDefault();
                    verify();
                }
            });
            range.addEventListener('change', function () {
                if (!byKeyboard && !rangeY) verify();
            });
        });
        check.addEventListener('click', verify);
        renew.addEventListener('click', function () {
            say('', '');
            load();
        });

        openSound.addEventListener('click', function () {
            say('', '');
            box.classList.add('is-sound');
            loadSound();
        });
        listen.addEventListener('click', play);
        checkCode.addEventListener('click', verifyCode);
        code.addEventListener('keydown', function (e) {
            if (e.key !== 'Enter') return;
            e.preventDefault();
            verifyCode();
        });
        back.addEventListener('click', async function () {
            silence();
            sound = null;
            say('', '');
            box.classList.remove('is-sound');
            await load();
            openSound.focus();
        });

        if (kind === 'place') {
            var held = null;
            piece.addEventListener('pointerdown', function (e) {
                if (busy || !puzzle) return;
                e.preventDefault();
                held = {
                    fromX: e.clientX, fromY: e.clientY,
                    x: Number(rangeX.value), y: Number(rangeY.value)
                };
                piece.setPointerCapture(e.pointerId);
                piece.classList.add('is-held');
            });
            piece.addEventListener('pointermove', function (e) {
                if (!held) return;
                // The image may be shown smaller than it is.
                var scale = puzzle.width / image.clientWidth;
                rangeX.value = held.x + (e.clientX - held.fromX) * scale;
                rangeY.value = held.y + (e.clientY - held.fromY) * scale;
                show();
            });
            var release = function (answer) {
                return function () {
                    if (!held) return;
                    held = null;
                    piece.classList.remove('is-held');
                    if (answer) verify();
                };
            };
            piece.addEventListener('pointerup', release(true));
            piece.addEventListener('pointercancel', release(false));
        }

        // Already solved: the form came back for another field.
        if (!value.value) load();
    }

    function initAll() {
        document.querySelectorAll('[data-captcha]').forEach(initCaptcha);
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', initAll);
    } else {
        initAll();
    }
})();
