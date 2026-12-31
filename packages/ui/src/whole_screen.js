// Lets the page reach every edge of a phone's screen. Only then do browsers say how much of each
// edge the phone takes for itself, which `theme.css` passes on. The page that `dx` generates has
// the tag already, and a second one isn't reliably combined with it.
const viewport = document.querySelector("meta[name=viewport]");
if (viewport) viewport.content += ", viewport-fit=cover";

// An iPhone held sideways reports the notch's size on both sides, so say which side it is on.
// Turning straight from one side to the other doesn't change the page's size, so listen for the
// turn too. While the side isn't known, `theme.css` keeps both clear.
const noteNotch = () => {
    const side = { 90: "left", "-90": "right" }[window.orientation];
    if (side) document.documentElement.dataset.notch = side;
    else delete document.documentElement.dataset.notch;
};
noteNotch();
window.addEventListener("orientationchange", noteNotch);
window.addEventListener("resize", noteNotch);
screen.orientation?.addEventListener?.("change", noteNotch);
