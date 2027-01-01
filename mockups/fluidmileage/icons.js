// The app icon concepts and the small glyphs. Original art, plain script (window.Icons).
// Frame: 1024 canvas, 824 body on the Big Sur grid, the same squircle as the other Fluid apps.
(function () {
  const f = n => +n.toFixed(1);
  function squircle(x, y, w, r) {
    const R = x + w, B = y + w, k = n => f(n * r);
    const c = [[1.5287, 0], [1.0885, 0], [.8684, 0], [.6315, .0749], [.3728, .1691], [.1691, .3728], [.0749, .6315], [0, .8684], [0, 1.0885], [0, 1.5287]];
    const side = m => { const p = m.map(a => a.join(' ')); return `L${p[0]}C${p[1]} ${p[2]} ${p[3]}C${p[4]} ${p[5]} ${p[6]}C${p[7]} ${p[8]} ${p[9]}`; };
    const v = [...c].reverse();
    return `M${f(x + k(1.5287))} ${y}` + side(c.map(([a, b]) => [f(R - k(a)), f(y + k(b))])) + side(v.map(([a, b]) => [f(R - k(a)), f(B - k(b))])) +
      side(c.map(([a, b]) => [f(x + k(a)), f(B - k(b))])) + side(v.map(([a, b]) => [f(x + k(a)), f(y + k(b))])) + 'Z';
  }
  const BODY = squircle(100, 100, 824, 185.4);
  let uid = 0;
  // Each concept draws with g(stops) for a gradient fill and o(art) for a lit, shadowed object.
  const concepts = [
    { id: 'route', name: 'Road to the pin', idea: 'A road runs straight up to a map pin.', bg: ['#3f8cff', '#0a45b8'],
      art: (g, o) => o(`<path d="M392 800L470 470H554L632 800Z" fill="${g('#59616e', '#22272f')}"/><path d="M512 500v44M512 584v62M512 690v84" stroke="#fff" stroke-width="17" stroke-linecap="round"/>`) +
        o(`<path d="M512 610C452 512 366 456 366 356a146 146 0 0 1 292 0C658 456 572 512 512 610Z" fill="${g('#ff9a4d', '#ee4a10')}"/><circle cx="512" cy="356" r="62" fill="${g('#fff', '#ffe3d0')}"/>`) + shine('M396 330a118 118 0 0 1 74-84') },
    { id: 'coinpin', name: 'Coin pin', idea: 'A map pin holding a gold coin: miles turned into money back.', bg: ['#ffffff', '#dfe3e8'],
      art: (g, o) => o(`<path d="M512 812C424 668 292 584 292 438a220 220 0 0 1 440 0C732 584 600 668 512 812Z" fill="${g('#3f8cff', '#0b46b4')}"/>`) +
        o(`<circle cx="512" cy="436" r="136" fill="${g('#ffe89c', '#c47c10')}"/><circle cx="512" cy="436" r="110" fill="${g('#ffd661', '#eca31d')}"/><path d="M462 464L512 414L562 464" fill="none" stroke="#fff6d2" stroke-width="28" stroke-linecap="round" stroke-linejoin="round"/>`, 1) + shine('M322 400a192 192 0 0 1 104-136') },
    { id: 'gauge', name: 'Dial', idea: 'A dashboard dial with an orange needle.', bg: ['#4b525e', '#15181d'],
      art: (g, o) => o(`<circle cx="512" cy="512" r="298" fill="${g('#ffffff', '#c3c9d2')}"/><circle cx="512" cy="512" r="262" fill="${g('#20242b', '#343a45')}"/>`) +
        Array.from({ length: 11 }, (_, i) => `<path d="M512 288v${i % 5 ? 30 : 50}" transform="rotate(${-125 + i * 25} 512 512)" stroke="${i > 7 ? '#ff7a2b' : '#fff'}" stroke-width="${i % 5 ? 13 : 20}" stroke-linecap="round"/>`).join('') +
        o(`<path d="M494 536L662 356L540 552Z" fill="${g('#ffa35c', '#f0500f')}" stroke="#f0500f" stroke-width="10" stroke-linejoin="round"/><circle cx="512" cy="540" r="46" fill="${g('#fff', '#b9c0ca')}"/>`, 1) },
    { id: 'highway', name: 'Open road', idea: 'A highway to the horizon under a low sun.', bg: ['#ffb45c', '#f0592a'],
      art: (g, o, clip) => clip(`<circle cx="512" cy="470" r="128" fill="${g('#fff6d8', '#ffdd84')}"/><path d="M0 520H1024V1024H0Z" fill="${g('#37506b', '#1c2c40')}"/><path d="M0 520L190 420L350 505L470 440L640 520L800 410L1024 520Z" fill="${g('#4c6a88', '#37506b')}"/>`) +
        clip(`<path d="M486 520H538L760 940H264Z" fill="${g('#7b8593', '#2a3038')}"/><path d="M512 548v28M512 606v46M512 692v66M512 806v110" stroke="#fff" stroke-width="20" stroke-linecap="round"/>`) },
    { id: 'map', name: 'Folded map', idea: 'A paper map with the route marked and a pin at the end.', bg: ['#ff8a4a', '#d9400c'],
      art: (g, o) => o(`<path d="M262 340L428 282V712L262 770Z" fill="${g('#ffffff', '#e2e6ea')}"/><path d="M428 282L596 340V770L428 712Z" fill="${g('#dfe5ea', '#bcc5cd')}"/><path d="M596 340L762 282V712L596 770Z" fill="${g('#ffffff', '#e2e6ea')}"/>`) +
        `<path d="M318 660L318 560L428 500L500 526V620L596 652L672 560" fill="none" stroke="#0f5bd6" stroke-width="30" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="2 52"/>` +
        o(`<path d="M672 560C640 506 588 474 588 418a84 84 0 0 1 168 0C756 474 704 506 672 560Z" fill="${g('#4c97ff', '#0b46b4')}"/><circle cx="672" cy="418" r="34" fill="#fff"/>`, 1) },
    { id: 'car', name: 'Company car', idea: 'The front of a white car, headlights on.', bg: ['#4a93ff', '#0a45b8'],
      art: (g, o) => o(`<rect x="292" y="640" width="96" height="116" rx="34" fill="#1b1f26"/><rect x="636" y="640" width="96" height="116" rx="34" fill="#1b1f26"/><path d="M344 476L392 336Q406 298 446 298H578Q618 298 632 336L680 476Z" fill="${g('#ffffff', '#d5dbe3')}"/><path d="M386 470L424 358Q430 340 450 340H574Q594 340 600 358L638 470Z" fill="${g('#54616f', '#1e252e')}"/><path d="M326 470H698Q756 470 756 532V650Q756 696 710 696H314Q268 696 268 650V532Q268 470 326 470Z" fill="${g('#ffffff', '#c2cad4')}"/>`) +
        o(`<circle cx="342" cy="556" r="38" fill="${g('#fff7cf', '#ffc94a')}"/><circle cx="682" cy="556" r="38" fill="${g('#fff7cf', '#ffc94a')}"/>`, 1) + `<rect x="424" y="536" width="176" height="44" rx="22" fill="#2a313b"/><rect x="438" y="622" width="148" height="34" rx="10" fill="#ff6a1f"/>` },
    { id: 'wheel', name: 'Steering wheel', idea: 'A leather steering wheel, seen from the driver\u2019s seat.', bg: ['#f7f8fa', '#cfd5dc'],
      art: (g, o) => o(`<circle cx="512" cy="512" r="256" fill="none" stroke="${g('#4a515c', '#15181d')}" stroke-width="74"/><path d="M276 470H748V528C660 528 602 566 580 760H444C422 566 364 528 276 528Z" fill="${g('#5b6370', '#1d2128')}"/>`) +
        o(`<circle cx="512" cy="522" r="74" fill="${g('#4a93ff', '#0a45b8')}"/>`, 1) + shine('M296 420a236 236 0 0 1 130-124') },
    { id: 'signpost', name: 'Signpost', idea: 'Two road signs pointing to two sites.', bg: ['#ffd45e', '#f2a012'],
      art: (g, o) => o(`<rect x="484" y="252" width="56" height="560" rx="24" fill="${g('#ffffff', '#aab2bc')}"/>`) +
        o(`<path d="M330 306H646L728 380L646 454H330Q306 454 306 430V330Q306 306 330 306Z" fill="${g('#4a93ff', '#0a45b8')}"/><path d="M694 500H378L296 574L378 648H694Q718 648 718 624V524Q718 500 694 500Z" fill="${g('#ff8f45', '#e2430c')}"/>`) +
        `<path d="M372 380H610M650 574H414" stroke="#fff" stroke-width="26" stroke-linecap="round"/>` },
    { id: 'meter', name: 'Parking meter', idea: 'A parking meter with time left on it.', bg: ['#ff7a5c', '#c92a35'],
      art: (g, o) => o(`<rect x="480" y="600" width="64" height="226" rx="22" fill="${g('#e8ecf1', '#8c96a3')}"/><path d="M354 416a158 158 0 0 1 316 0V566Q670 640 596 640H428Q354 640 354 566Z" fill="${g('#ffffff', '#b8c1cc')}"/>`) +
        `<path d="M400 420a112 112 0 0 1 224 0Z" fill="${g('#26303c', '#46515f')}"/>` + o(`<path d="M512 420L584 344" stroke="#ff7a2b" stroke-width="22" stroke-linecap="round"/><rect x="452" y="480" width="120" height="30" rx="15" fill="#3a4552"/><circle cx="512" cy="570" r="30" fill="${g('#ffe07c', '#e39a14')}"/>`, 1) },
    { id: 'ab', name: 'Point to point', idea: 'A route from one stop to the next, in thick enamel.', bg: ['#ffffff', '#e2e5e9'],
      art: (g, o) => o(`<path d="M330 694H500L500 330H694" fill="none" stroke="${g('#4a93ff', '#0a45b8')}" stroke-width="86" stroke-linejoin="round" stroke-linecap="round"/>`) +
        o(`<circle cx="330" cy="694" r="92" fill="${g('#ffffff', '#d4dae1')}"/><circle cx="330" cy="694" r="48" fill="${g('#454c57', '#15181d')}"/><circle cx="694" cy="330" r="112" fill="${g('#ff9a4d', '#ea4a10')}"/><circle cx="694" cy="330" r="46" fill="#fff"/>`) },
    { id: 'compass', name: 'Compass', idea: 'A brass compass with an orange north.', bg: ['#2f6fe0', '#0b2f7d'],
      art: (g, o) => o(`<circle cx="512" cy="512" r="292" fill="${g('#ffe49a', '#b0700f')}"/><circle cx="512" cy="512" r="246" fill="${g('#ffffff', '#dde3e9')}"/>`) +
        [0, 90, 180, 270].map(a => `<path d="M512 296v36" transform="rotate(${a} 512 512)" stroke="#59636f" stroke-width="18" stroke-linecap="round"/>`).join('') +
        o(`<g transform="rotate(38 512 512)"><path d="M512 332L564 512H460Z" fill="${g('#ff9a4d', '#e8460e')}"/><path d="M512 692L564 512H460Z" fill="${g('#5a6472', '#2b323b')}"/></g><circle cx="512" cy="512" r="26" fill="#fff"/>`, 1) },
    { id: 'case', name: 'Work trip', idea: 'A briefcase with a map pin for its clasp.', bg: ['#5a6472', '#1d2229'],
      art: (g, o) => o(`<path d="M416 380V330Q416 288 458 288H566Q608 288 608 330V380" fill="none" stroke="${g('#e8b06a', '#a3682a')}" stroke-width="42"/><rect x="258" y="372" width="508" height="376" rx="62" fill="${g('#e59a4f', '#a85618')}"/><path d="M258 520V434Q258 372 320 372H704Q766 372 766 434V520Q512 604 258 520Z" fill="${g('#f3b36d', '#c97428')}"/>`) +
        o(`<path d="M512 688C484 640 436 612 436 562a76 76 0 0 1 152 0C588 612 540 640 512 688Z" fill="${g('#4c97ff', '#0b46b4')}"/><circle cx="512" cy="562" r="30" fill="#fff"/>`, 1) },
  ];
  function shine(d) { return `<path d="${d}" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="16" stroke-linecap="round"/>`; }
  const tints = { default: null, dark: ['#3a404a', '#0e1013'], light: ['#ffffff', '#e4e7eb'], blue: ['#3f8cff', '#0a45b8'], orange: ['#ffa04f', '#e2480f'], plum: ['#a45be0', '#4a1f8f'] };
  function app(id, size, tint, label) {
    const c = concepts.find(x => x.id === id) || concepts[0], p = 'k' + (++uid); let defs = '', n = 0;
    const g = (a, b) => { const i = p + 'g' + (n++); defs += `<linearGradient id="${i}" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`; return `url(#${i})`; };
    const o = (a, small) => `<g filter="url(#${p}${small ? 't' : 's'})">${a}</g>`;
    const clip = a => `<g clip-path="url(#${p}c)">${a}</g>`;
    const bg = tints[tint] || c.bg, fill = g(bg[0], bg[1]), art = c.art(g, o, clip);
    const sh = (i, dy, sd, op) => `<filter id="${p}${i}" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="${dy}" stdDeviation="${sd}" flood-color="#07122b" flood-opacity="${op}"/></filter>`;
    return `<svg viewBox="100 100 824 836" width="${size}" height="${size}" ${label ? `role="img" aria-label="${label}"` : 'aria-hidden="true"'}><defs>${defs}${sh('s', 20, 18, .34)}${sh('t', 9, 8, .3)}<clipPath id="${p}c"><path d="${BODY}"/></clipPath></defs><path d="${BODY}" fill="${fill}"/>${art}<path d="${BODY}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="5"/></svg>`;
  }
  // Flat glyphs, 24 px grid, 2 px line.
  const G = {
    home: 'M4 11l8-7 8 7M6 10v10h12V10', timeline: 'M7 5v14M7 5h.01M7 12h.01M7 19h.01M12 5h8M12 12h8M12 19h8', trips: 'M6 19a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM18 9a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM8 17h6a3 3 0 0 0 3-3V9', sites: 'M12 21c-4-5-7-7.5-7-11a7 7 0 0 1 14 0c0 3.5-3 6-7 11ZM12 12.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z',
    expenses: 'M6 3h12v18l-3-2-3 2-3-2-3 2V3ZM9 8h6M9 12h6', reports: 'M4 7h16v12H4ZM4 11h16M8 15h3', team: 'M9 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM3 20c0-4 2.5-6 6-6s6 2 6 6M16 5a3 3 0 0 1 0 6M18 14c2 .8 3 3 3 6', settings: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 9a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM9 19a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z',
    plus: 'M12 5v14M5 12h14', search: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14ZM16 16l5 5', copy: 'M9 9h11v11H9ZM5 15H4V4h11v1', paste: 'M8 5H5v16h14V5h-3M9 3h6v4H9ZM12 11v6M9.5 14.5L12 17l2.5-2.5', x: 'M6 6l12 12M18 6L6 18', back: 'M15 5l-7 7 7 7', next: 'M9 5l7 7-7 7', down: 'M5 9l7 7 7-7', check: 'M5 13l4 4L19 7',
    car: 'M5 16V12l2-6h10l2 6v4ZM5 12h14M7 16v3M17 16v3', parking: 'M5 4h14v16H5ZM10 17V8h3a2.5 2.5 0 0 1 0 5.5h-3', toll: 'M5 20V9h5v11M10 12l10-5M3 20h18', fuel: 'M5 20V5h8v15M3 20h12M7 9h4M13 12h3v5a2 2 0 0 0 4 0V9l-3-3', charge: 'M13 3L6 13h5l-1 8 7-10h-5Z', food: 'M7 3v7M5 3v5a2 2 0 0 0 4 0V3M7 10v11M16 21V3c-3 2-3 7-3 9h3', other: 'M12 8h.01M12 12v5M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z',
    edit: 'M4 20l1-5L16 4l4 4L9 19ZM14 6l4 4', trash: 'M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13', in: 'M12 4v11M7 10l5 5 5-5M4 20h16', out: 'M12 16V5M7 9l5-5 5 5M4 20h16', map: 'M4 6l5-2 6 2 5-2v14l-5 2-6-2-5 2ZM9 4v14M15 6v14', list: 'M4 6h16M4 12h16M4 18h16', pin: 'M9 4h6l-1 6 3 3H7l3-3ZM12 13v7', more: 'M5 12h.01M12 12h.01M19 12h.01', warn: 'M12 4L2.5 20h19ZM12 10v5M12 17.5h.01',
    play: 'M8 5l11 7-11 7Z', stop: 'M7 7h10v10H7Z', pause: 'M9 6v12M15 6v12', undo: 'M8 5L4 9l4 4M4 9h10a5 5 0 0 1 0 10h-3', swap: 'M4 8h14l-4-4M20 16H6l4 4', split: 'M12 21v-7L6 8M12 14l6-6M6 13V8h5M18 13V8h-5', clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 7v5l3 2', filter: 'M4 6h16M7 12h10M10 18h4', camera: 'M4 8h4l2-3h4l2 3h4v11H4ZM12 16.5a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z', lock: 'M6 11h12v9H6ZM8 11V8a4 4 0 0 1 8 0v3',
    eye: 'M2.5 12C5 7.5 8 6 12 6s7 1.5 9.5 6c-2.5 4.5-5.5 6-9.5 6s-7-1.5-9.5-6ZM12 14.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z', bell: 'M6 17V11a6 6 0 0 1 12 0v6l2 1H4ZM10 21h4', plug: 'M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0ZM12 17v4', device: 'M7 3h10v18H7ZM11 18h2', sync: 'M20 11a8 8 0 0 0-14-4L4 9M4 4v5h5M4 13a8 8 0 0 0 14 4l2-2M20 20v-5h-5', backup: 'M4 6c0-3 16-3 16 0v12c0 3-16 3-16 0ZM4 6c0 3 16 3 16 0M4 12c0 3 16 3 16 0', globe: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM3 12h18M12 3c5 5 5 13 0 18-5-5-5-13 0-18', help: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.8.4-1 1-1 1.700M12 17h.01',
    palette: 'M12 3a9 9 0 1 0 0 18c2 0 1.5-2 1-3s0-3 2-3h3c2 0 3-1 3-3 0-5-4-9-9-9ZM7.5 12h.01M9.5 7.5h.01M14.5 7.5h.01', access: 'M12 6h.01M5 9l7 1 7-1M12 10v5M12 15l-3 6M12 15l3 6', ruler: 'M3 9h18v7H3ZM7 9v3M11 9v4M15 9v3M19 9v3'
  };
  const glyph = (n, s = 22) => `<svg class="gl" viewBox="0 0 24 24" width="${s}" height="${s}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${G[n] || G.other}"/></svg>`;
  window.Icons = { app, glyph, concepts, tints };
})();
