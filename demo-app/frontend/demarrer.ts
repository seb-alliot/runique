// /start and its tabs: the scene next to the steps plays the step on
// screen. GSAP and ScrollTrigger are loaded before this script (classic
// scripts, globals). The scene is described by the page itself:
// - `data-layer` names a part of the scene (terminal, tree, an open file…);
// - a step's `data-show` lists the parts it shows, `data-show-after` the ones
//   that appear once its terminal has played;
// - a tree entry's `data-from` names the step it appears at, its `data-open`
//   the steps it is highlighted at;
// - a step's `<template class="start-term">` is what its terminal plays.
(function () {
    if (typeof gsap === 'undefined' || typeof ScrollTrigger === 'undefined') return;
    gsap.registerPlugin(ScrollTrigger);
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');

    const words = (value: string | undefined) => (value || '').split(/\s+/).filter(Boolean);

    // Sets the scene of `page` up and returns what undoes it.
    function init(page: HTMLElement): () => void {
        // Data: the scene's parts, the steps and the table of contents.
        const stage = page.querySelector<HTMLElement>('.start-stage');
        const story = page.querySelector<HTMLElement>('.start-story');
        if (!stage || !story) return () => {};
        const term = stage.querySelector<HTMLElement>('[data-term]');
        const layers = new Map<string, HTMLElement>();
        stage.querySelectorAll<HTMLElement>('[data-layer]').forEach(el => layers.set(el.dataset.layer || '', el));
        const appearing = [...stage.querySelectorAll<HTMLElement>('[data-from]')];
        const highlighted = [...stage.querySelectorAll<HTMLElement>('[data-open]')];
        const steps = [...page.querySelectorAll<HTMLElement>('.start-step')];
        const tocLinks = [...page.querySelectorAll<HTMLAnchorElement>('.start-toc a')];
        const order = steps.map(step => step.dataset.step || '');

        let current = '';
        let typing: GsapTimeline | null = null;
        const visible = new Set<string>();

        page.classList.add('is-animated');

        // A part that comes into view: a tree's entries or a file's lines
        // arrive one after the other.
        function reveal(el: HTMLElement, speed: number) {
            const items = el.matches('ul')
                ? [...el.querySelectorAll<HTMLElement>('li:not([data-from])')]
                : [...el.querySelectorAll<HTMLElement>('.start-line')];
            if (items.length) gsap.fromTo(items, { autoAlpha: 0, x: -8 }, { autoAlpha: 1, x: 0, duration: speed, stagger: speed / 8 });
        }

        function setScene(step: HTMLElement, speed: number) {
            const shown = new Set(words(step.dataset.show));
            layers.forEach((el, name) => {
                const on = shown.has(name);
                if (name === 'terminal') {
                    gsap.to(el, { autoAlpha: on ? 1 : 0, yPercent: on ? 0 : 100, duration: speed, ease: 'power2.out' });
                } else {
                    gsap.to(el, { autoAlpha: on ? 1 : 0, duration: on ? speed : speed / 2 });
                }
                if (on && !visible.has(name)) reveal(el, speed);
                if (on) visible.add(name);
                else visible.delete(name);
            });
            // Files that appear at a step stay from then on.
            const at = order.indexOf(current);
            appearing.forEach(el => {
                const on = at >= order.indexOf(el.dataset.from || '');
                const was = el.dataset.on === '1';
                // Not there yet: out of the tree, without leaving an empty row.
                if (on && !was) gsap.fromTo(el, { display: '', autoAlpha: 0, x: -8 }, { autoAlpha: 1, x: 0, duration: speed, delay: speed });
                if (!on && was) gsap.set(el, { display: 'none', autoAlpha: 0 });
                el.dataset.on = on ? '1' : '';
            });
            highlighted.forEach(el => el.classList.toggle('is-open', words(el.dataset.open).includes(current)));
        }

        // One line of the terminal: a command typed after its prompt, or an output.
        function line(source: HTMLElement, cwd: string): { el: HTMLElement; text: string; cmd: boolean; source: HTMLElement } {
            const el = document.createElement('p');
            el.className = source.className;
            const text = source.textContent || '';
            const cmd = source.hasAttribute('data-cmd');
            if (cmd) {
                const prompt = document.createElement('span');
                prompt.className = 'start-prompt';
                prompt.textContent = `${source.dataset.cwd || cwd} $ `;
                el.append(prompt);
            }
            return { el, text, cmd, source };
        }

        // A new line at the bottom of the terminal, which follows it like a real one.
        function push(el: HTMLElement, startAtTop = false) {
            if (!term) return;
            term.append(el);
            term.scrollTop = startAtTop ? 0 : term.scrollHeight;
        }

        // Plays the step's terminal (commands typed, outputs shown one by
        // one), then shows the parts that wait for it.
        function play(step: HTMLElement) {
            typing?.kill();
            term?.replaceChildren();
            const instant = reduced.matches;
            typing = gsap.timeline();
            const script = step.querySelector<HTMLTemplateElement>('template.start-term');
            if (script && term) {
                const cwd = script.dataset.cwd || '~';
                const lines = [...script.content.querySelectorAll<HTMLElement>('p')].map(p => line(p, cwd));
                for (const { el, text, cmd, source } of lines) {
                    if (cmd) {
                        const typed = document.createElement('span');
                        typed.className = 'start-typed';
                        const caret = document.createElement('span');
                        caret.className = 'start-caret';
                        el.append(typed, caret);
                        const count = { n: 0 };
                        typing.call(() => { push(el); }, [], instant ? '>' : '+=0.15');
                        typing.to(count, {
                            n: text.length,
                            duration: instant ? 0 : Math.min(0.8, text.length * 0.0175),
                            ease: 'none',
                            onUpdate: () => { typed.textContent = text.slice(0, Math.round(count.n)); },
                        });
                        typing.call(() => { caret.remove(); }, [], instant ? '>' : '+=0.125');
                    } else {
                        // Copied with its elements: an icon (a check) stays.
                        el.replaceChildren(...[...source.childNodes].map(n => n.cloneNode(true)));
                        typing.call(() => { push(el, source.hasAttribute('data-scroll-start')); }, [], instant ? '>' : '+=0.09');
                    }
                }
            }
            // What waits for the terminal opens once its output has had time to be read.
            for (const name of words(step.dataset.showAfter)) {
                const el = layers.get(name);
                if (!el) continue;
                typing.fromTo(el,
                    { autoAlpha: 0, scale: 0.92 },
                    { autoAlpha: 1, scale: 1, duration: instant ? 0 : 0.45, ease: 'power2.out' },
                    instant ? '>' : '+=1.25');
            }
        }

        function activate(step: HTMLElement) {
            const id = step.dataset.step || '';
            if (id === current) return;
            current = id;
            steps.forEach(s => s.classList.toggle('is-active', s === step));
            tocLinks.forEach(a => {
                if (a.hash === `#${id}`) a.setAttribute('aria-current', 'step');
                else a.removeAttribute('aria-current');
            });
            setScene(step, reduced.matches ? 0 : 0.225);
            play(step);
        }

        // Starting state: the editor alone.
        gsap.set([...layers.values()], { autoAlpha: 0 });
        const terminal = layers.get('terminal');
        if (terminal) gsap.set(terminal, { yPercent: 100 });
        // A page where no file appears (Installer) has none: GSAP warns on an empty target.
        if (appearing.length) gsap.set(appearing, { display: 'none', autoAlpha: 0 });

        // Each step takes the scene when it reaches the reading line.
        steps.forEach(step => {
            ScrollTrigger.create({
                trigger: step,
                start: 'top 65%',
                end: 'bottom 65%',
                onToggle: self => { if (self.isActive) activate(step); },
            });
        });

        const bar = page.querySelector<HTMLElement>('.start-progress-bar');
        if (bar) {
            gsap.fromTo(bar, { scaleX: 0 }, {
                scaleX: 1,
                ease: 'none',
                scrollTrigger: { trigger: story, start: 'top 65%', end: 'bottom 65%', scrub: true },
            });
        }

        // A slight parallax on the scene's background halo, unless motion is reduced.
        const mm = gsap.matchMedia();
        mm.add('(prefers-reduced-motion: no-preference)', () => {
            gsap.to(stage.querySelector('.start-halo--a')!, { yPercent: 60, ease: 'none', scrollTrigger: { trigger: story, start: 'top bottom', end: 'bottom top', scrub: true } });
            gsap.to(stage.querySelector('.start-halo--b')!, { yPercent: -60, ease: 'none', scrollTrigger: { trigger: story, start: 'top bottom', end: 'bottom top', scrub: true } });
        });

        // The first step plays as soon as the page opens, without waiting for a scroll.
        if (steps[0]) activate(steps[0]);

        return () => {
            typing?.kill();
            mm.revert();
            ScrollTrigger.getAll().forEach(trigger => trigger.kill());
        };
    }

    const first = document.querySelector<HTMLElement>('.start-page');
    if (!first) return;
    let undo = init(first);

    // A tab opened through htmx: the old walkthrough's scene is undone, the
    // new one set up on what was swapped in.
    document.body.addEventListener('htmx:afterSwap', () => {
        const page = document.querySelector<HTMLElement>('.start-page');
        if (!page) return;
        undo();
        window.docCopyInit?.(page);
        undo = init(page);
    });
})();
