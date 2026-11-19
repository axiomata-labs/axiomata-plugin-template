// A plugin for Hauch in JavaScript: it answers the hook `filter-recognised` and shows a page. Built into a
// WebAssembly component by `scripts/release.sh` (componentize-qjs, QuickJS inside). Every call meets a fresh
// instance: what must last goes into `storage` (the right "storage" in plugin.base.json).
//
// WIT names become camelCase in JavaScript; a `result` is returned or thrown, an `option` is a value or undefined,
// a `variant` is { tag, val }.

import log from "axiomata:plugin/log@0.1.0";
import settings from "axiomata:plugin/settings@0.1.0";
import storage from "axiomata:plugin/storage@0.1.0";

const KEY = "greeting";

// QuickJS has no TextEncoder: UTF-8 by hand, for the bytes `storage` keeps.
const toBytes = (text) => Uint8Array.from(unescape(encodeURIComponent(text)), (c) => c.charCodeAt(0));
const fromBytes = (bytes) => {
    let text = "";
    for (const byte of bytes) {
        text += String.fromCharCode(byte);
    }
    return decodeURIComponent(escape(text));
};

function kept() {
    const bytes = storage.get(KEY);
    return bytes === undefined ? "" : fromBytes(bytes);
}

function words() {
    return settings.language().startsWith("de")
        ? { title: "Beispiel", word: "Ersetzt „Hallo Welt“ durch", keep: "Behalten" }
        : { title: "Example", word: "Replaces “hello world” with", keep: "Keep" };
}

function show() {
    const w = words();
    return {
        nodes: [
            { parent: undefined, block: { tag: "card", val: w.title } },
            {
                parent: 0,
                block: {
                    tag: "field",
                    val: { id: "instead", label: w.word, value: kept(), placeholder: "Hallo Hauch" },
                },
            },
            { parent: 0, block: { tag: "button", val: { id: "keep", label: w.keep, primary: true } } },
        ],
    };
}

// The page on Hauch's page "Plugins".
export const page = {
    show,
    handle(event) {
        if (event.action.tag === "clicked" && event.action.val === "keep") {
            const field = event.fields.find(([id]) => id === "instead");
            storage.set(KEY, toBytes(field ? field[1] : ""));
            log.log("info", "kept");
        }
        return show();
    },
};

// What Hauch calls: the text it recognised; return the text changed, or undefined to leave it.
export const hooks = {
    filterRecognised(text, language) {
        const instead = kept();
        if (!instead || !/hallo welt/i.test(text)) {
            return undefined;
        }
        // A function, not the string itself: "$&" in what the user typed stays as typed.
        return text.replace(/hallo welt/gi, () => instead);
    },
};
