{
  const I = window.Icons, g = document.getElementById('grid'), v = document.getElementById('view'); let sel = 0;
  const sizes = [96, 64, 48, 32, 20], tints = ['default', 'dark', 'light', 'blue', 'orange', 'plum'];
  g.innerHTML = I.concepts.map((c, i) => `<button id="i${i}" data-i="${i}">${I.app(c.id, 132)}<b>${i + 1}. ${c.name}</b><span>${c.idea}</span></button>`).join('');
  const show = () => { const c = I.concepts[sel];
    g.querySelectorAll('button').forEach((b, i) => b.setAttribute('aria-pressed', i === sel));
    v.innerHTML = `<div class="w">${I.app(c.id, 240)}<div><h2>${sel + 1}. ${c.name}</h2><span class="d">Real sizes on light and dark, then the color choices people could pick in Settings.</span>${['l', 'k'].map(k => `<div class="s ${k}">${sizes.map(s => I.app(c.id, s)).join('')}</div>`).join('')}<div class="s" style="padding-inline:0">${tints.map(t => I.app(c.id, 72, t, t)).join('')}</div></div></div>`; };
  g.addEventListener('click', e => { const b = e.target.closest('button'); if (b) { sel = +b.dataset.i; show(); if (innerWidth < 800) v.scrollIntoView({ behavior: 'smooth' }); } });
  show();
}
