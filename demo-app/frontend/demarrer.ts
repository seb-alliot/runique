// /demarrer: the scene next to the steps plays the step on screen. GSAP and
// ScrollTrigger are loaded before this script (classic scripts, globals).
(function () {
    const page = document.querySelector<HTMLElement>('.start-page');
    if (!page || typeof gsap === 'undefined' || typeof ScrollTrigger === 'undefined') return;
    gsap.registerPlugin(ScrollTrigger);

    // Data: the scene's parts, the steps and the table of contents.
    const stage = page.querySelector<HTMLElement>('.start-stage')!;
    const ext = stage.querySelector<HTMLElement>('[data-ext]')!;
    const terminal = stage.querySelector<HTMLElement>('[data-terminal]')!;
    const term = stage.querySelector<HTMLElement>('[data-term]')!;
    const tree = stage.querySelector<HTMLElement>('[data-tree]')!;
    const treeItems = [...tree.querySelectorAll<HTMLElement>('li')];
    const treeEmpty = stage.querySelector<HTMLElement>('[data-tree-empty]')!;
    const browser = stage.querySelector<HTMLElement>('[data-browser]')!;
    const file = stage.querySelector<HTMLElement>('[data-file]')!;
    const envEntry = stage.querySelector<HTMLElement>('[data-env-file]');
    const steps = [...page.querySelectorAll<HTMLElement>('.start-step')];
    const tocLinks = [...page.querySelectorAll<HTMLAnchorElement>('.start-toc a')];
    const order = steps.map(step => step.dataset.step || '');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');

    page.classList.add('is-animated');

    let current = '';
    let typing: GsapTimeline | null = null;
    let treeShown = false;

    // What the scene shows from each step on.
    const reached = (id: string) => order.indexOf(current) >= order.indexOf(id);

    function setLayers(speed: number) {
        const showExt = current === 'editeur';
        // On the .env step the terminal steps aside for the open file.
        const showFile = current === 'env';
        const showTerminal = reached('terminal') && !showFile;
        const showTree = reached('nouveau-projet');
        gsap.to(ext, { autoAlpha: showExt ? 1 : 0, y: showExt ? 0 : -12, duration: speed });
        gsap.to(terminal, { autoAlpha: showTerminal ? 1 : 0, yPercent: showTerminal ? 0 : 100, duration: speed, ease: 'power2.out' });
        gsap.to(file, { autoAlpha: showFile ? 1 : 0, duration: speed });
        envEntry?.classList.toggle('is-open', showFile);
        gsap.set(treeEmpty, { display: showTree ? 'none' : 'block' });
        gsap.set(tree, { display: showTree ? 'block' : 'none' });
        // The files appear once, when the project is created.
        if (showTree && !treeShown) {
            gsap.fromTo(treeItems, { autoAlpha: 0, x: -8 }, { autoAlpha: 1, x: 0, duration: speed, stagger: speed / 8 });
        }
        treeShown = showTree;
        if (current !== 'lancement') {
            gsap.to(browser, { autoAlpha: 0, scale: 0.92, duration: speed / 2 });
        }
    }

    // One line of the terminal: a command typed after its prompt, or an output.
    function line(source: HTMLElement, cwd: string): { el: HTMLElement; text: string; cmd: boolean } {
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
        return { el, text, cmd };
    }

    // Plays the step's terminal: commands typed, outputs shown one by one.
    function play(step: HTMLElement) {
        typing?.kill();
        term.replaceChildren();
        const script = step.querySelector<HTMLTemplateElement>('template.start-term');
        if (!script) return;
        const cwd = script.dataset.cwd || '~';
        const lines = [...script.content.querySelectorAll<HTMLElement>('p')].map(p => line(p, cwd));
        const instant = reduced.matches;
        typing = gsap.timeline();
        for (const { el, text, cmd } of lines) {
            if (cmd) {
                const typed = document.createElement('span');
                typed.className = 'start-typed';
                const caret = document.createElement('span');
                caret.className = 'start-caret';
                el.append(typed, caret);
                const count = { n: 0 };
                typing.call(() => { term.append(el); });
                typing.to(count, {
                    n: text.length,
                    duration: instant ? 0 : Math.min(1.6, text.length * 0.035),
                    ease: 'none',
                    onUpdate: () => { typed.textContent = text.slice(0, Math.round(count.n)); },
                });
                typing.call(() => { caret.remove(); }, [], instant ? '>' : '+=0.25');
            } else {
                el.textContent = text;
                typing.call(() => { term.append(el); }, [], instant ? '>' : '+=0.18');
            }
        }
        // The browser opens once the server's output has had time to be read.
        if (step.dataset.step === 'lancement') {
            typing.fromTo(browser,
                { autoAlpha: 0, scale: 0.92 },
                { autoAlpha: 1, scale: 1, duration: instant ? 0 : 0.9, ease: 'power2.out' },
                instant ? '>' : '+=2.5');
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
        setLayers(reduced.matches ? 0 : 0.45);
        play(step);
    }

    // Starting state: the editor alone.
    gsap.set([ext, terminal, browser, file], { autoAlpha: 0 });
    gsap.set(terminal, { yPercent: 100 });
    gsap.set(tree, { display: 'none' });

    // Each step takes the scene when it reaches the reading line.
    steps.forEach(step => {
        ScrollTrigger.create({
            trigger: step,
            start: 'top 65%',
            end: 'bottom 65%',
            onToggle: self => { if (self.isActive) activate(step); },
        });
    });

    const story = page.querySelector<HTMLElement>('.start-story')!;
    const bar = page.querySelector<HTMLElement>('.start-progress-bar');
    if (bar) {
        gsap.to(bar, {
            scaleX: 1,
            ease: 'none',
            scrollTrigger: { trigger: story, start: 'top 65%', end: 'bottom 65%', scrub: true },
        });
    }

    // A slight parallax on the scene's background glow, unless motion is reduced.
    const mm = gsap.matchMedia();
    mm.add('(prefers-reduced-motion: no-preference)', () => {
        gsap.to('.start-glow--a', { yPercent: 60, ease: 'none', scrollTrigger: { trigger: story, start: 'top bottom', end: 'bottom top', scrub: true } });
        gsap.to('.start-glow--b', { yPercent: -60, ease: 'none', scrollTrigger: { trigger: story, start: 'top bottom', end: 'bottom top', scrub: true } });
    });

    // The first step plays as soon as the page opens, without waiting for a scroll.
    if (steps[0]) activate(steps[0]);
})();
