// Runs before first paint so returning Hell Mode players never see the normal theme flash.
// It lives in a file because the production CSP blocks inline scripts.
try {
  if (localStorage.getItem("aaidle:hell-mode-active:v1") === "true") {
    document.documentElement.classList.add("hell-mode");
  }
} catch {
  // Ignore unavailable browser storage
}
