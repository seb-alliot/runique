// Globals the pages provide to these scripts (classic scripts, not modules).

// highlight.min.js, loaded before the scripts that use it.
declare const hljs: {
    highlightAll(): void;
    highlightElement(el: HTMLElement): void;
};

// gsap.min.js and ScrollTrigger.min.js (/demarrer): only what the pages use.
type GsapTarget = Element | Element[] | string | object;
type GsapVars = Record<string, unknown>;

interface GsapTimeline {
    to(target: GsapTarget, vars: GsapVars, position?: string): GsapTimeline;
    fromTo(target: GsapTarget, from: GsapVars, to: GsapVars, position?: string): GsapTimeline;
    call(callback: () => void, params?: unknown[], position?: string): GsapTimeline;
    kill(): void;
}

declare const gsap: {
    registerPlugin(...plugins: unknown[]): void;
    to(target: GsapTarget, vars: GsapVars): unknown;
    set(target: GsapTarget, vars: GsapVars): unknown;
    fromTo(target: GsapTarget, from: GsapVars, to: GsapVars): unknown;
    timeline(vars?: GsapVars): GsapTimeline;
    matchMedia(): { add(query: string, setup: () => void): void; revert(): void };
};

declare const ScrollTrigger: {
    getAll(): { kill(): void }[];
    create(vars: {
        trigger: Element;
        start?: string;
        end?: string;
        onToggle?: (self: { isActive: boolean }) => void;
    }): unknown;
};

interface Window {
    hljs?: typeof hljs;
    // Set by doc_copy.ts, used by comparatif.ts after an htmx swap.
    docCopyInit?: (root: ParentNode) => void;
    // Google Tag Manager queue, created by consent.ts.
    dataLayer?: unknown[];
}
