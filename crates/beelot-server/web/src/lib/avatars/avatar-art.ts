// The drawings of the avatars a player may choose (US-235), on the 64 x 64 box of `Avatar.svelte`, as data: an element name and
// its attributes. The module is a chunk of its own that the page loads when a seat first wears an avatar, so the script every
// player downloads does not carry the drawings (and, importing nothing, it drags no shared chunk along).
export type Part = [tag: string, attributes: Record<string, string>];

export const ART: Record<string, Part[]> = {
  "bee": [
    ["ellipse", { "cx": "23", "cy": "18", "rx": "9", "ry": "12", "fill": "#fff", "opacity": ".9", "transform": "rotate(-25 23 18)" }],
    ["ellipse", { "cx": "41", "cy": "18", "rx": "9", "ry": "12", "fill": "#fff", "opacity": ".9", "transform": "rotate(25 41 18)" }],
    ["ellipse", { "cx": "32", "cy": "37", "rx": "19", "ry": "16", "fill": "#f5a300" }],
    ["path", { "d": "M24 23q-2 14 0 28M32 21v32M40 23q2 14 0 28", "fill": "none", "stroke": "#241a05", "stroke-width": "4.5", "stroke-linecap": "round" }],
    ["circle", { "cx": "25", "cy": "34", "r": "2.2", "fill": "#241a05" }],
    ["circle", { "cx": "39", "cy": "34", "r": "2.2", "fill": "#241a05" }],
    ["path", { "d": "M28 41q4 3 8 0", "fill": "none", "stroke": "#241a05", "stroke-width": "2", "stroke-linecap": "round" }]
  ],
  "fox": [
    ["path", { "d": "M10 8l17 14-9 20zM54 8L37 22l9 20z", "fill": "#d9531e" }],
    ["path", { "d": "M12 24c0 0 10-6 20-6s20 6 20 6l-8 28-12 8-12-8z", "fill": "#f2792c" }],
    ["path", { "d": "M16 38l16 22 16-22-16 6z", "fill": "#fff" }],
    ["circle", { "cx": "24", "cy": "33", "r": "2.4", "fill": "#241a05" }],
    ["circle", { "cx": "40", "cy": "33", "r": "2.4", "fill": "#241a05" }],
    ["circle", { "cx": "32", "cy": "52", "r": "2.6", "fill": "#241a05" }]
  ],
  "owl": [
    ["path", { "d": "M12 12l8 8h24l8-8v32c0 10-9 16-20 16S12 54 12 44z", "fill": "#7a4e2d" }],
    ["circle", { "cx": "23", "cy": "30", "r": "9.5", "fill": "#fff" }],
    ["circle", { "cx": "41", "cy": "30", "r": "9.5", "fill": "#fff" }],
    ["circle", { "cx": "23", "cy": "30", "r": "4.2", "fill": "#241a05" }],
    ["circle", { "cx": "41", "cy": "30", "r": "4.2", "fill": "#241a05" }],
    ["path", { "d": "M32 34l-4 7h8z", "fill": "#ffb703" }],
    ["path", { "d": "M22 50q4 3 5 0M32 50q4 3 5 0M42 50q-4 3-5 0", "fill": "none", "stroke": "#c9a27b", "stroke-width": "2", "stroke-linecap": "round" }]
  ],
  "cat": [
    ["path", { "d": "M10 10l14 12H12zM54 10L40 22h12z", "fill": "#7d7d8f" }],
    ["circle", { "cx": "32", "cy": "35", "r": "20", "fill": "#9a9aad" }],
    ["path", { "d": "M12 18l6 14 8-12zM52 18l-6 14-8-12z", "fill": "#7d7d8f" }],
    ["circle", { "cx": "24", "cy": "33", "r": "3", "fill": "#241a05" }],
    ["circle", { "cx": "40", "cy": "33", "r": "3", "fill": "#241a05" }],
    ["path", { "d": "M29 41h6l-3 3.5z", "fill": "#ff7a92" }],
    [
      "path",
      {
        "d": "M32 44.5q-4 4-8 2M32 44.5q4 4 8 2M9 38l12 2M9 46l12-3M55 38l-12 2M55 46l-12-3",
        "fill": "none",
        "stroke": "#241a05",
        "stroke-width": "1.4",
        "stroke-linecap": "round"
      }
    ]
  ],
  "bear": [
    ["circle", { "cx": "15", "cy": "17", "r": "9", "fill": "#8a5a2b" }],
    ["circle", { "cx": "49", "cy": "17", "r": "9", "fill": "#8a5a2b" }],
    ["circle", { "cx": "15", "cy": "17", "r": "4.5", "fill": "#d9a46c" }],
    ["circle", { "cx": "49", "cy": "17", "r": "4.5", "fill": "#d9a46c" }],
    ["circle", { "cx": "32", "cy": "35", "r": "21", "fill": "#a8703a" }],
    ["ellipse", { "cx": "32", "cy": "43", "rx": "10", "ry": "8", "fill": "#e8c597" }],
    ["circle", { "cx": "24", "cy": "31", "r": "2.6", "fill": "#241a05" }],
    ["circle", { "cx": "40", "cy": "31", "r": "2.6", "fill": "#241a05" }],
    ["ellipse", { "cx": "32", "cy": "40", "rx": "3.6", "ry": "2.6", "fill": "#241a05" }]
  ],
  "frog": [
    ["circle", { "cx": "20", "cy": "20", "r": "10", "fill": "#4caf3f" }],
    ["circle", { "cx": "44", "cy": "20", "r": "10", "fill": "#4caf3f" }],
    ["ellipse", { "cx": "32", "cy": "40", "rx": "23", "ry": "17", "fill": "#4caf3f" }],
    ["circle", { "cx": "20", "cy": "20", "r": "6", "fill": "#fff" }],
    ["circle", { "cx": "44", "cy": "20", "r": "6", "fill": "#fff" }],
    ["circle", { "cx": "21", "cy": "21", "r": "3", "fill": "#241a05" }],
    ["circle", { "cx": "43", "cy": "21", "r": "3", "fill": "#241a05" }],
    ["path", { "d": "M16 42q16 12 32 0", "fill": "none", "stroke": "#1d5c18", "stroke-width": "2.6", "stroke-linecap": "round" }]
  ],
  "penguin": [
    ["ellipse", { "cx": "32", "cy": "36", "rx": "19", "ry": "23", "fill": "#1f2a44" }],
    ["ellipse", { "cx": "32", "cy": "41", "rx": "12", "ry": "16", "fill": "#fff" }],
    ["circle", { "cx": "26", "cy": "27", "r": "2.4", "fill": "#1f2a44" }],
    ["circle", { "cx": "38", "cy": "27", "r": "2.4", "fill": "#1f2a44" }],
    ["path", { "d": "M26 32h12l-6 7z", "fill": "#ff9f1c" }]
  ],
  "crown": [
    ["path", { "d": "M10 46V20l12 12 10-18 10 18 12-12v26z", "fill": "#ffc83d", "stroke": "#b07a00", "stroke-width": "2", "stroke-linejoin": "round" }],
    ["rect", { "x": "10", "y": "46", "width": "44", "height": "7", "rx": "2", "fill": "#e0a21a" }],
    ["circle", { "cx": "32", "cy": "38", "r": "3.4", "fill": "#ff5c7a" }],
    ["circle", { "cx": "21", "cy": "40", "r": "2.4", "fill": "#4ff0bd" }],
    ["circle", { "cx": "43", "cy": "40", "r": "2.4", "fill": "#7ee0ff" }]
  ]
};
