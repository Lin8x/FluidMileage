// Runs before the app, in the oldest browsers too, so keep it plain. Without these the screens can't be drawn.
(function () {
  var ok = window.CSS && CSS.supports && CSS.supports("container-type", "inline-size") && Array.prototype.at;
  if (ok) return;
  window.fmOld = true;
  addEventListener("DOMContentLoaded", function () {
    var b = document.createElement("div");
    b.setAttribute("style", "font:18px/1.5 sans-serif;padding:72px 24px;max-width:30em;margin:auto");
    b.innerHTML = "<h1 style='font-size:24px'>One update is needed first</h1><p>FluidMileage can't draw its pages because a part of this device is too old.</p><p>" +
      (/Android/.test(navigator.userAgent) ? "Open the Play Store, search for <b>Android System WebView</b>, and tap <b>Update</b>. Do the same for <b>Chrome</b>." : "Install the updates for this computer.") +
      " Then open FluidMileage again. Your drives are safe.</p>";
    var app = document.getElementById("app");
    app.parentNode.removeChild(app); // the app itself can't start here, and would cover this
    document.documentElement.style.cssText = document.body.style.cssText = "height:auto;overflow:auto;background:#fff;color:#14181d";
    document.body.appendChild(b);
  });
})();
