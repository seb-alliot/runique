(function () {
    const select = document.querySelector<HTMLSelectElement>('.changelog-picker select');
    if (select) select.addEventListener('change', () => select.form!.submit());
})();
