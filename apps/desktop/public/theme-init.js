// Apply the stored theme before the stylesheet and React render to avoid a
// white flash on dark-theme startup. This file is same-origin and CSP-safe.
(() => {
  try {
    const stored = localStorage.getItem("sentinel.theme");
    const prefersDark = window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? false;
    const dark = stored === "dark" || (stored !== "light" && prefersDark);
    const root = document.documentElement;
    root.classList.toggle("dark", dark);
    root.dataset.theme = dark ? "dark" : "light";
    root.style.colorScheme = dark ? "dark" : "light";
    root.style.backgroundColor = dark ? "#0b1217" : "#f2efe7";
  } catch {
    // Local storage can be unavailable in locked-down WebViews.
  }
})();
