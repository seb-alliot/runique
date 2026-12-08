// Globals the pages provide to these scripts (classic scripts, not modules).

// highlight.min.js, loaded before the scripts that use it.
declare const hljs: {
    highlightAll(): void;
    highlightElement(el: HTMLElement): void;
};

interface Window {
    hljs?: typeof hljs;
    // Set by doc_copy.ts, used by comparatif.ts after an htmx swap.
    docCopyInit?: (root: ParentNode) => void;
    // Google Tag Manager queue, created by consent.ts.
    dataLayer?: unknown[];
}
