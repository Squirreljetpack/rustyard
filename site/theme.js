(() => {
  const root = document.documentElement;
  const KEY = "rustyard-theme";
  const read = () => {
    try {
      return localStorage.getItem(KEY);
    } catch {
      return null;
    }
  };
  const apply = (theme) => {
    root.dataset.theme = theme;
    try {
      localStorage.setItem(KEY, theme);
    } catch {}
  };
  root.dataset.theme = read() === "dark" ? "dark" : "light";

  const label = (button) => {
    const dark = root.dataset.theme === "dark";
    button.setAttribute("aria-pressed", String(dark));
    button.setAttribute("aria-label", dark ? "Switch to light mode" : "Switch to dark mode");
    button.title = dark ? "Light mode" : "Dark mode";
  };

  const toggle = (button) => {
    const next = root.dataset.theme === "dark" ? "light" : "dark";
    const still =
      !document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (still) {
      apply(next);
      label(button);
      return;
    }
    const box = button.getBoundingClientRect();
    const x = box.left + box.width / 2;
    const y = box.top + box.height / 2;
    const reach = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
    root.classList.add("switching");
    const change = document.startViewTransition(() => {
      apply(next);
      label(button);
    });
    change.finished.finally(() => root.classList.remove("switching"));
    change.ready.then(() => {
      root.animate(
        { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${reach}px at ${x}px ${y}px)`] },
        {
          duration: 700,
          easing: "cubic-bezier(0.65, 0, 0.35, 1)",
          pseudoElement: "::view-transition-new(root)",
        },
      );
    });
  };

  document.addEventListener("DOMContentLoaded", () => {
    for (const button of document.querySelectorAll(".theme-toggle")) {
      button.hidden = false;
      label(button);
      button.addEventListener("click", () => toggle(button));
    }
  });
})();
