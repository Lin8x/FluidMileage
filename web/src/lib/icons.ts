// Flat line glyphs on a 24 px grid. Original art.
export const G = {
  days: "M7 5v14M7 5h.01M7 12h.01M7 19h.01M12 5h8M12 12h8M12 19h8",
  totals: "M4 7h16v12H4ZM4 11h16M8 15h3",
  places: "M12 21c-4-5-7-7.5-7-11a7 7 0 0 1 14 0c0 3.5-3 6-7 11ZM12 12.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z",
  set: "M4 7h9M17 7h3M4 17h3M11 17h9M15 9a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM9 19a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z",
  plus: "M12 5v14M5 12h14", copy: "M9 9h11v11H9ZM5 15H4V4h11v1", paste: "M8 5H5v16h14V5h-3M9 3h6v4H9ZM12 11v6M9.5 14.5L12 17l2.5-2.5",
  back: "M15 5l-7 7 7 7", next: "M9 5l7 7-7 7", down: "M5 9l7 7 7-7", check: "M5 13l4 4L19 7", trash: "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13",
  in: "M12 4v11M7 10l5 5 5-5M4 20h16", out: "M12 16V5M7 9l5-5 5 5M4 20h16", map: "M4 6l5-2 6 2 5-2v14l-5 2-6-2-5 2ZM9 4v14M15 6v14",
  list: "M4 6h16M4 12h16M4 18h16", stop: "M7 7h10v10H7Z", filter: "M4 6h16M7 12h10M10 18h4", lock: "M6 11h12v9H6ZM8 11V8a4 4 0 0 1 8 0v3", bell: "M6 17V11a6 6 0 0 1 12 0v6l2 1H4ZM10 21h4",
} as const;
export type Glyph = keyof typeof G;
