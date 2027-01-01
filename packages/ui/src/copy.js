// Puts `text`, which is declared before this, on the clipboard, and returns whether it did.
try {
    await navigator.clipboard.writeText(text);
    return true;
} catch {
    // Not every webview has that, or allows it. Copying what is selected needs no permission.
}
const focused = document.activeElement;
const field = document.createElement("textarea");
field.value = text;
field.readOnly = true;
field.style.cssText = "position: fixed; top: 0; opacity: 0; font-size: 16px;";
document.body.append(field);
field.select();
let isCopied = false;
try {
    isCopied = document.execCommand("copy");
} catch {
    // The player is given the text instead.
}
field.remove();
focused?.focus({ preventScroll: true });
return isCopied;
