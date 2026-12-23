/**
 * Runique Color Picker — keeps the color input and its code (the text sent) in sync.
 * Triggered by data-color-picker attributes, safe for CSP (no inline JS).
 */
(function () {
    var HEX_CODE = /^#(?:[0-9a-f]{3}){1,2}$/i;

    // A color input only takes #rrggbb: #abc is written #aabbcc.
    // Null for a code it can't show (empty, or not finished).
    function pickerValue(code) {
        if (!HEX_CODE.test(code)) return null;
        if (code.length === 4) {
            code = '#' + code[1] + code[1] + code[2] + code[2] + code[3] + code[3];
        }
        return code.toLowerCase();
    }

    function initColorPicker(container) {
        var picker = container.querySelector('[data-color-input]');
        var text = container.querySelector('[data-color-text]');
        if (!picker || !text) return;

        // Every color field brings this script, so it can run several times on
        // a page: a picker is only set up once. A property rather than an
        // attribute, which a clone of the field would carry along.
        if (container.runiqueColorPicker) return;
        container.runiqueColorPicker = true;

        picker.addEventListener('input', function () {
            text.value = picker.value;
        });

        function showCode() {
            var value = pickerValue(text.value.trim());
            if (value) picker.value = value;
        }
        text.addEventListener('input', showCode);
        showCode();
    }

    function initAll() {
        document.querySelectorAll('[data-color-picker]').forEach(initColorPicker);
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', initAll);
    } else {
        initAll();
    }
})();
