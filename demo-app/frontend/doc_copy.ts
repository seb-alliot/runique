(function () {
    if (!navigator.clipboard) return;

    const isFr = document.documentElement.lang === 'fr';
    const copy = isFr ? 'Copier' : 'Copy';
    const done = isFr ? 'Copié' : 'Copied';

    // A copy button on each code block of `root` that has none yet: run again
    // on content swapped in by htmx.
    function docCopyInit(root: ParentNode) {
        root.querySelectorAll<HTMLElement>('.doc-block-content pre').forEach(function (pre) {
            const parent = pre.parentNode as HTMLElement;
            if (parent.classList.contains('doc-code-wrap')) return;
            const wrap = document.createElement('div');
            wrap.className = 'doc-code-wrap';
            parent.insertBefore(wrap, pre);
            wrap.appendChild(pre);

            const btn = document.createElement('button');
            btn.type = 'button';
            btn.className = 'doc-copy-btn';
            btn.textContent = copy;
            btn.addEventListener('click', function () {
                navigator.clipboard.writeText(pre.innerText).then(function () {
                    btn.textContent = done;
                    setTimeout(function () { btn.textContent = copy; }, 1500);
                });
            });
            wrap.appendChild(btn);
        });
    }

    window.docCopyInit = docCopyInit;
    docCopyInit(document);
})();
