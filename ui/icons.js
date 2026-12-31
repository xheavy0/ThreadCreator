// Studio-grade 24x24 vector SVG icon catalog for ThreadTrack.
// Consistent crisp geometric geometry, duotone depth fills, and category-harmonized accents.

const wrap = (body, bg = 'rgba(255,255,255,0.03)') =>
  `<svg class="t-ico" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" style="--ib:${bg}">${body}</svg>`;

export const TOOL_ICONS = {
  // Basic
  sel: wrap(
    `<path d="M5.5 3.5L18.5 11.4L12.6 13.1L15.4 19.2L12.8 20.4L10 14.3L5.5 17.6V3.5Z" fill="#f1f2f4" stroke="#0d0e10" stroke-width="1.2" stroke-linejoin="round"/>`,
    'rgba(212,255,58,0.12)'
  ),
  erase: wrap(
    `<path d="M14.5 5.2L19.8 10.5C20.4 11.1 20.4 12.1 19.8 12.7L13.5 19H7.2L4.2 16C3.6 15.4 3.6 14.4 4.2 13.8L12.3 5.2C12.9 4.6 13.9 4.6 14.5 5.2Z" fill="#ff8a80" fill-opacity=".26" stroke="#ff8a80" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M9.5 8.2L15.8 14.5M12.5 19H20" stroke="#f1f2f4" stroke-width="1.7" stroke-linecap="round"/>`,
    'rgba(255,107,107,0.10)'
  ),
  rule: wrap(
    `<rect x="3.5" y="9" width="17" height="6" rx="1.5" transform="rotate(-38 12 12)" fill="#f5c451" fill-opacity=".25" stroke="#f5c451" stroke-width="1.6"/>
     <path d="M9 12.2L10.6 13.8M11.6 10.2L12.8 11.4M14 8.2L15.6 9.8" stroke="#f5c451" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(245,196,81,0.10)'
  ),
  note: wrap(
    `<path d="M5 4.5H19V15L14.5 19.5H5V4.5Z" fill="#ffe082" fill-opacity=".24" stroke="#ffe082" stroke-width="1.6" stroke-linejoin="round"/>
     <path d="M14.5 19.5V15H19M8.5 9H15.5M8.5 12.5H13" stroke="#ffe082" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(255,224,130,0.10)'
  ),

  // Road & Arena Geometry
  pen: wrap(
    `<path d="M4.5 18.5C6.5 9.5 10.5 15.5 13 10.5C14.8 7 17 5.5 19.5 5.5" stroke="#c89f72" stroke-width="4.4" stroke-linecap="round"/>
     <path d="M4.5 18.5C6.5 9.5 10.5 15.5 13 10.5C14.8 7 17 5.5 19.5 5.5" stroke="#f1f2f4" stroke-width="1.2" stroke-linecap="round" stroke-dasharray="2.5 2.5"/>`,
    'rgba(200,159,114,0.12)'
  ),
  arena: wrap(
    `<polygon points="8.2,3.5 15.8,3.5 20.5,8.2 20.5,15.8 15.8,20.5 8.2,20.5 3.5,15.8 3.5,8.2" fill="#d4ff3a" fill-opacity=".16" stroke="#d4ff3a" stroke-width="1.75" stroke-linejoin="round"/>
     <polygon points="9.6,7 14.4,7 17,9.6 17,14.4 14.4,17 9.6,17 7,14.4 7,9.6" stroke="#f1f2f4" stroke-width="1.2" stroke-dasharray="2 2"/>
     <circle cx="12" cy="12" r="2" fill="#d4ff3a"/>`,
    'rgba(212,255,58,0.12)'
  ),
  wall: wrap(
    `<rect x="3.5" y="7" width="17" height="10" rx="1.5" fill="#94a3b8" fill-opacity=".22" stroke="#cbd5e1" stroke-width="1.6"/>
     <path d="M3.5 12H20.5M9.5 7V12M15.5 7V12M6.5 12V17M12.5 12V17M18 12V17" stroke="#cbd5e1" stroke-width="1.3"/>`,
    'rgba(148,163,184,0.12)'
  ),
  field: wrap(
    `<ellipse cx="12" cy="13" rx="8.5" ry="6" fill="#63b353" fill-opacity=".3" stroke="#7dd869" stroke-width="1.6"/>
     <path d="M8.5 14.5L7.5 10.5M8.5 14.5L10 11M13 15L12.5 10M13 15L15 11.2M16.5 14L17 11" stroke="#b6f086" stroke-width="1.4" stroke-linecap="round"/>`,
    'rgba(125,216,105,0.10)'
  ),
  verge: wrap(
    `<rect x="3.5" y="4" width="17" height="16" rx="2.5" fill="#5d9c48" fill-opacity=".3" stroke="#7dd869" stroke-width="1.4"/>
     <rect x="9" y="4" width="6" height="16" fill="#a88b68"/>
     <path d="M12 6.5V9.5M12 12V15M12 17V18.5" stroke="#f1f2f4" stroke-width="1.2" stroke-linecap="round"/>`,
    'rgba(125,216,105,0.10)'
  ),
  ang: wrap(
    `<path d="M4 18.5H12L19.5 6" stroke="#c89f72" stroke-width="4" stroke-linejoin="miter"/>
     <path d="M4 18.5H12L19.5 6" stroke="#f1f2f4" stroke-width="1.1" stroke-dasharray="2.5 2.5"/>
     <circle cx="12" cy="18.5" r="2.4" fill="#ff7d5c" stroke="#f1f2f4" stroke-width="1"/>`,
    'rgba(200,159,114,0.12)'
  ),
  arc: wrap(
    `<path d="M5.5 20V13C5.5 8.5 8.5 5.5 13 5.5H20" stroke="#c89f72" stroke-width="4"/>
     <path d="M5.5 20V13C5.5 8.5 8.5 5.5 13 5.5H20" stroke="#f1f2f4" stroke-width="1.1" stroke-dasharray="2.5 2.5"/>`,
    'rgba(200,159,114,0.12)'
  ),
  plr: wrap(
    `<rect x="3.5" y="6" width="17" height="12" fill="#8c9399" fill-opacity=".45" stroke="#c9d0d6" stroke-width="1.7"/>
     <path d="M3.5 12H20.5M9.2 6V18M14.8 6V18" stroke="#c9d0d6" stroke-width="1" stroke-opacity=".6"/>`,
    'rgba(140,147,153,0.14)'
  ),
  plo: wrap(
    `<ellipse cx="12" cy="12" rx="8.8" ry="6.4" fill="#8c9399" fill-opacity=".45" stroke="#c9d0d6" stroke-width="1.7"/>
     <ellipse cx="12" cy="12" rx="4.6" ry="3.2" stroke="#c9d0d6" stroke-width="1" stroke-opacity=".6"/>`,
    'rgba(140,147,153,0.14)'
  ),
  fence: wrap(
    `<path d="M3.5 9.5H20.5M3.5 14.5H20.5" stroke="#f2c46b" stroke-width="2"/>
     <path d="M6 5.5V19M12 5.5V19M18 5.5V19" stroke="#c08a4c" stroke-width="2.6" stroke-linecap="round"/>`,
    'rgba(242,196,107,0.12)'
  ),
  ring: wrap(
    `<circle cx="12" cy="12" r="7.5" stroke="#c89f72" stroke-width="3.6"/>
     <circle cx="12" cy="12" r="7.5" stroke="#f1f2f4" stroke-width="1.1" stroke-dasharray="2.5 2.5"/>`,
    'rgba(200,159,114,0.12)'
  ),
  join: wrap(
    `<path d="M4.5 17.5C9.5 17.5 10.5 11 14 10.5" stroke="#c89f72" stroke-width="3.2" stroke-linecap="round"/>
     <circle cx="16.5" cy="9" r="4" stroke="#c89f72" stroke-width="2.4"/>
     <circle cx="4.5" cy="17.5" r="2.3" fill="#d4ff3a"/>
     <circle cx="12.5" cy="10.8" r="2.3" fill="#d4ff3a"/>`,
    'rgba(212,255,58,0.10)'
  ),
  wid: wrap(
    `<rect x="9.2" y="4" width="5.6" height="16" rx="1" fill="#c89f72" fill-opacity=".85"/>
     <path d="M3.5 12H7.5M3.5 12L5.8 9.7M3.5 12L5.8 14.3M20.5 12H16.5M20.5 12L18.2 9.7M20.5 12L18.2 14.3" stroke="#f1f2f4" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(200,159,114,0.10)'
  ),
  block: wrap(
    `<rect x="3.5" y="7" width="17" height="5.5" rx="1.2" fill="#f1f2f4" stroke="#ff5c4d" stroke-width="1.4"/>
     <path d="M6 12.5L8.5 7M11 12.5L13.5 7M16 12.5L18.5 7" stroke="#ff4b3a" stroke-width="2.2"/>
     <path d="M6.5 12.5V18.5M17.5 12.5V18.5" stroke="#b9bbc2" stroke-width="1.8" stroke-linecap="round"/>`,
    'rgba(255,75,58,0.12)'
  ),

  // Elevation, Jumps, Banking
  up: wrap(
    `<path d="M4 18.5H20V6.5L4 18.5Z" fill="#ff9a4d" fill-opacity=".28" stroke="#ff9a4d" stroke-width="1.75" stroke-linejoin="round"/>
     <path d="M7.5 12L12.5 8.2M12.5 8.2H9.5M12.5 8.2V11" stroke="#ffd2a8" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(255,154,77,0.11)'
  ),
  down: wrap(
    `<path d="M20 18.5H4V6.5L20 18.5Z" fill="#58b7ff" fill-opacity=".28" stroke="#58b7ff" stroke-width="1.75" stroke-linejoin="round"/>
     <path d="M11.5 8.2L16.5 12M16.5 12H13.5M16.5 12V9.2" stroke="#bae2ff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(88,183,255,0.11)'
  ),
  gap: wrap(
    `<path d="M3 18.5V13.5L9.5 11.5V18.5H3ZM14.5 18.5V13.5H21V18.5H14.5Z" fill="#a88b68" fill-opacity=".8"/>
     <path d="M6.5 10.5C9.2 5.5 14.8 5.5 17.5 10.5" stroke="#ff5470" stroke-width="1.8" stroke-linecap="round" stroke-dasharray="2.5 2"/>
     <path d="M15.4 10.5H17.8V8.1" stroke="#ff5470" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(255,84,112,0.11)'
  ),
  drop: wrap(
    `<path d="M3.5 18.5V9H12V14.5H20.5V18.5H3.5Z" fill="#a88b68" fill-opacity=".75" stroke="#d774ff" stroke-width="1.4" stroke-linejoin="round"/>
     <path d="M16.2 6V11.8M16.2 11.8L13.7 9.4M16.2 11.8L18.7 9.4" stroke="#d774ff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(215,116,255,0.11)'
  ),
  dip: wrap(
    `<path d="M3 10.5C7 10.5 8 16.5 12 16.5C16 16.5 17 10.5 21 10.5V19H3V10.5Z" fill="#4fd0c4" fill-opacity=".28" stroke="#4fd0c4" stroke-width="1.7" stroke-linejoin="round"/>`,
    'rgba(79,208,196,0.11)'
  ),
  hump: wrap(
    `<path d="M3 17C7 17 8 8.5 12 8.5C16 8.5 17 17 21 17H3Z" fill="#e6c14d" fill-opacity=".28" stroke="#e6c14d" stroke-width="1.7" stroke-linejoin="round"/>`,
    'rgba(230,193,77,0.11)'
  ),
  kick: wrap(
    `<path d="M3.5 17.5L19 7.5V17.5H3.5Z" fill="#ffd34d" fill-opacity=".3" stroke="#ffd34d" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M19 7.5V17.5" stroke="#ff6b35" stroke-width="2.4" stroke-linecap="round"/>
     <path d="M8.5 15.5L14 12" stroke="#ffd34d" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(255,211,77,0.12)'
  ),
  tl: wrap(
    `<path d="M4 17.5L20 17.5L20 7.5L4 17.5Z" fill="#ffd9f0" fill-opacity=".25" stroke="#ffd9f0" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M19.5 7.5V17.5" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/>`,
    'rgba(255,217,240,0.10)'
  ),
  tr: wrap(
    `<path d="M20 17.5L4 17.5L4 7.5L20 17.5Z" fill="#c9e4ff" fill-opacity=".25" stroke="#c9e4ff" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M4.5 7.5V17.5" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/>`,
    'rgba(201,228,255,0.10)'
  ),
  jpad: wrap(
    `<rect x="4" y="14.5" width="16" height="4.5" rx="1.5" fill="#133d38" stroke="#39f0d8" stroke-width="1.6"/>
     <path d="M7.5 11.5L12 7L16.5 11.5M8.5 7.5L12 4L15.5 7.5" stroke="#d4ff3a" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(57,240,216,0.12)'
  ),

  // Bridges & Tunnels
  brw: wrap(
    `<rect x="3" y="9" width="18" height="3" rx="1" fill="#d59a5b"/>
     <path d="M6.5 12V19M12 12V19M17.5 12V19M4.5 9V6.5M19.5 9V6.5M4.5 7H19.5" stroke="#d59a5b" stroke-width="1.6" stroke-linecap="round"/>`,
    'rgba(213,154,91,0.11)'
  ),
  brl: wrap(
    `<path d="M3 13H21M5 13V18.5M9.5 13V18.5M14.5 13V18.5M19 13V18.5" stroke="#c98a4a" stroke-width="1.6" stroke-linecap="round"/>
     <path d="M3 13C7 6.5 17 6.5 21 13" stroke="#e5b175" stroke-width="1.6" stroke-linecap="round"/>`,
    'rgba(201,138,74,0.11)'
  ),
  brs: wrap(
    `<path d="M3.5 18.5V8H20.5V18.5H16.5C16.5 15.2 14.6 13.2 12 13.2C9.4 13.2 7.5 15.2 7.5 18.5H3.5Z" fill="#b9c2c6" fill-opacity=".3" stroke="#cbd5e1" stroke-width="1.6" stroke-linejoin="round"/>`,
    'rgba(185,194,198,0.11)'
  ),
  tun: wrap(
    `<path d="M4 19V12C4 7.6 7.6 4 12 4C16.4 4 20 7.6 20 12V19H16V12.5C16 10.3 14.2 8.5 12 8.5C9.8 8.5 8 10.3 8 12.5V19H4Z" fill="#8d86c9" fill-opacity=".3" stroke="#a69fe0" stroke-width="1.6" stroke-linejoin="round"/>`,
    'rgba(141,134,201,0.12)'
  ),

  // World & Landmarks (Mountains, Buildings, Bunkers, Rocks, Pines)
  mount: wrap(
    `<path d="M2.5 19.5L9.5 6.5L14.2 13.5L16.8 10L21.5 19.5H2.5Z" fill="#94a3b8" fill-opacity=".28" stroke="#cbd5e1" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M7.2 10.8L9.5 6.5L11.7 10L9.8 11.2L8.4 10L7.2 10.8Z" fill="#f8fafc"/>`,
    'rgba(148,163,184,0.13)'
  ),
  rock: wrap(
    `<polygon points="4,18.5 6.5,10.5 12.5,7 18.5,11 20.5,18.5" fill="#7c8794" fill-opacity=".34" stroke="#a3b1bf" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M12.5 7L11 13.5L18.5 11M11 13.5L13.5 18.5" stroke="#a3b1bf" stroke-width="1.2"/>`,
    'rgba(124,135,148,0.12)'
  ),
  bldg: wrap(
    `<path d="M5 20V5.5L12 3.5L19 5.5V20H5Z" fill="#8fb6ff" fill-opacity=".2" stroke="#8fb6ff" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M8.5 8.5H10.5M13.5 8.5H15.5M8.5 12H10.5M13.5 12H15.5M10.5 20V16H13.5V20" stroke="#d4ff3a" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(143,182,255,0.12)'
  ),
  bunker: wrap(
    `<path d="M3.5 18.5L6.5 9.5H17.5L20.5 18.5H3.5Z" fill="#9ca3af" fill-opacity=".28" stroke="#d1d5db" stroke-width="1.65" stroke-linejoin="round"/>
     <rect x="8" y="12.5" width="8" height="2.4" rx=".8" fill="#0d0e10" stroke="#f5c451" stroke-width="1.1"/>`,
    'rgba(156,163,175,0.12)'
  ),
  pine: wrap(
    `<path d="M12 3.5L6.5 11H9.5L5.5 16.5H18.5L14.5 11H17.5L12 3.5Z" fill="#47d98c" fill-opacity=".28" stroke="#47d98c" stroke-width="1.6" stroke-linejoin="round"/>
     <path d="M12 16.5V20.5" stroke="#b27a43" stroke-width="2" stroke-linecap="round"/>`,
    'rgba(71,217,140,0.11)'
  ),

  // Water, Road Conditions, Underground & Railway
  river: wrap(
    `<path d="M3.5 16.5C6.5 11.5 9.5 15 12.5 11.5C15 8.5 17.5 6.5 20.5 7.5" stroke="#22b8ff" stroke-width="4.6" stroke-linecap="round"/>
     <path d="M5 16C7.8 12.2 10 14.6 12.8 11.5C15 9.2 17.4 7.6 19.6 8" stroke="#bae6fd" stroke-width="1.2" stroke-linecap="round" stroke-dasharray="3 2.5"/>`,
    'rgba(34,184,255,0.14)'
  ),
  pool: wrap(
    `<path d="M4 12.5C3.2 8.4 7 6.6 10.2 7.4C13 8.1 14.4 5.6 17.6 6.8C21.4 8.2 21.2 13.2 18.6 15.4C16.2 17.5 14.4 16.4 11.6 17.8C8 19.5 4.8 16.8 4 12.5Z" fill="#ff7a2e" fill-opacity=".34" stroke="#ff9a4d" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M8 11.6C9.4 10.6 10.6 12.6 12 11.6C13.4 10.6 14.6 12.6 16 11.6M9.6 14.6C10.6 13.9 11.6 15.3 12.8 14.6" stroke="#ffd34d" stroke-width="1.3" stroke-linecap="round"/>`,
    'rgba(255,122,46,0.13)'
  ),
  rock_brush: wrap(
    `<polygon points="3.5,18.5 5,13.5 9,12 12,14.5 12.5,18.5" fill="#7c8794" fill-opacity=".34" stroke="#a3b1bf" stroke-width="1.5" stroke-linejoin="round"/>
     <polygon points="14,19.5 15,16.5 18,15.8 20.5,17.6 20.8,19.5" fill="#7c8794" fill-opacity=".34" stroke="#a3b1bf" stroke-width="1.4" stroke-linejoin="round"/>
     <path d="M20 4L14.6 9.4" stroke="#d4ff3a" stroke-width="2.2" stroke-linecap="round"/><path d="M14.8 9.2C12.6 8.8 11.4 10.2 11.2 12C13 12 14.8 11.4 14.8 9.2Z" fill="#d4ff3a"/>`,
    'rgba(124,135,148,0.12)'
  ),
  wfall: wrap(
    `<path d="M3.5 6.5H11V17.5H20.5" stroke="#22b8ff" stroke-width="4" stroke-linejoin="round"/>
     <path d="M9.8 8V16M12.2 8V16" stroke="#f1f2f4" stroke-width="1.2" stroke-dasharray="2.5 1.8"/>
     <circle cx="13.6" cy="17.6" r="1.7" fill="#f1f2f4"/><circle cx="16.4" cy="18.2" r="1.2" fill="#e0f2fe"/>`,
    'rgba(34,184,255,0.14)'
  ),
  waterfall: wrap(
    `<path d="M4.5 5H13.5V16.5" stroke="#38bdf8" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M9.5 5V16M13.5 7V16.5" stroke="#e0f2fe" stroke-width="1.3" stroke-linecap="round" stroke-dasharray="2.5 2"/>
     <ellipse cx="13.5" cy="18.2" rx="6.5" ry="2.4" fill="#38bdf8" fill-opacity=".35" stroke="#bae6fd" stroke-width="1.4"/>`,
    'rgba(56,189,248,0.14)'
  ),
  wet: wrap(
    `<path d="M12 3.8C12 3.8 6.2 10.6 6.2 14.4C6.2 17.6 8.8 20.2 12 20.2C15.2 20.2 17.8 17.6 17.8 14.4C17.8 10.6 12 3.8 12 3.8Z" fill="#38bdf8" fill-opacity=".32" stroke="#38bdf8" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M9.4 14.6C9.4 16 10.5 17 11.8 17" stroke="#e0f2fe" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(56,189,248,0.13)'
  ),
  ice: wrap(
    `<path d="M12 3.5V20.5M4.6 7.8L19.4 16.2M19.4 7.8L4.6 16.2" stroke="#a5f3fc" stroke-width="1.7" stroke-linecap="round"/>
     <path d="M9.8 5.2L12 7.2L14.2 5.2M9.8 18.8L12 16.8L14.2 18.8M5.2 10.4L7.6 9.6L7.2 7.2M18.8 13.6L16.4 14.4L16.8 16.8" stroke="#e0f2fe" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(165,243,252,0.14)'
  ),
  cave: wrap(
    `<path d="M2.5 19.5L6 8.5L12 4.5L18.5 8.5L21.5 19.5H16.2C16.2 15.2 14.5 12.2 12 12.2C9.5 12.2 7.8 15.2 7.8 19.5H2.5Z" fill="#64748b" fill-opacity=".35" stroke="#cbd5e1" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M9.8 12.8L10.6 15.2L11.5 12.5M12.6 12.5L13.5 14.8L14.2 12.8" stroke="#94a3b8" stroke-width="1.2" stroke-linejoin="round"/>`,
    'rgba(100,116,139,0.14)'
  ),
  mineshaft: wrap(
    `<path d="M5 19.5V7H19V19.5" stroke="#d99654" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M7.5 19.5V9.5H16.5V19.5Z" fill="#0d0e10" fill-opacity=".85" stroke="#a8703b" stroke-width="1.3"/>
     <path d="M12 9.5V12.2" stroke="#f5c451" stroke-width="1.4"/><circle cx="12" cy="13.4" r="1.8" fill="#ffd84d"/>
     <path d="M9.2 19.5L10.2 16.2M14.8 19.5L13.8 16.2M9.4 18H14.6" stroke="#cbd5e1" stroke-width="1.2" stroke-linecap="round"/>`,
    'rgba(217,150,84,0.13)'
  ),
  rail: wrap(
    `<path d="M7 4V20M17 4V20" stroke="#cbd5e1" stroke-width="2" stroke-linecap="round"/>
     <path d="M4.5 6.5H19.5M4.5 10.2H19.5M4.5 13.8H19.5M4.5 17.5H19.5" stroke="#b27a43" stroke-width="1.8" stroke-linecap="round"/>`,
    'rgba(180,130,80,0.13)'
  ),
  train: wrap(
    `<rect x="5" y="4.5" width="14" height="12.5" rx="2.5" fill="#ff6b4a" fill-opacity=".26" stroke="#ff8866" stroke-width="1.65"/>
     <rect x="7.5" y="7.2" width="9" height="4.2" rx="1" fill="#38bdf8" fill-opacity=".45" stroke="#bae6fd" stroke-width="1.1"/>
     <circle cx="8.5" cy="14.2" r="1.2" fill="#ffd84d"/><circle cx="15.5" cy="14.2" r="1.2" fill="#ffd84d"/>
     <path d="M7.5 17L5.5 20.5M16.5 17L18.5 20.5M6.5 19H17.5" stroke="#cbd5e1" stroke-width="1.6" stroke-linecap="round"/>`,
    'rgba(255,107,74,0.14)'
  ),

  // Live VFX & Weather Emitters
  vfx_rain: wrap(
    `<path d="M6.8 13H17.2C19 13 20.2 11.7 20.2 10C20.2 8.4 19 7.2 17.4 7.1C16.8 5 14.9 3.6 12.6 3.6C10.1 3.6 8 5.4 7.7 7.8C5.6 8 4 9.5 4 11.4C4 12.3 5.2 13 6.8 13Z" fill="#60a5fa" fill-opacity=".24" stroke="#93c5fd" stroke-width="1.5" stroke-linejoin="round"/>
     <path d="M8.5 15.5L7.2 19.5M12.5 15.5L11.2 19.5M16.5 15.5L15.2 19.5" stroke="#38bdf8" stroke-width="1.8" stroke-linecap="round"/>`,
    'rgba(56,189,248,0.14)'
  ),
  vfx_snow: wrap(
    `<path d="M6.8 12.5H17.2C19 12.5 20.2 11.3 20.2 9.6C20.2 8 19 6.8 17.4 6.7C16.8 4.8 14.9 3.5 12.6 3.5C10.1 3.5 8 5.2 7.7 7.5C5.6 7.7 4 9.1 4 10.9C4 11.9 5.2 12.5 6.8 12.5Z" fill="#e0f2fe" fill-opacity=".22" stroke="#bae6fd" stroke-width="1.5" stroke-linejoin="round"/>
     <circle cx="8" cy="16" r="1.2" fill="#e0f2fe"/><circle cx="12" cy="18.2" r="1.3" fill="#a5f3fc"/><circle cx="16" cy="16" r="1.2" fill="#e0f2fe"/><circle cx="10" cy="19.8" r="1" fill="#e0f2fe"/>`,
    'rgba(186,230,253,0.14)'
  ),
  vfx_lightning: wrap(
    `<path d="M13.8 3L6.2 13H11.8L10.2 21L17.8 11H12.2L13.8 3Z" fill="#fde047" fill-opacity=".35" stroke="#fde047" stroke-width="1.65" stroke-linejoin="round"/>`,
    'rgba(253,224,71,0.15)'
  ),
  vfx_storm: wrap(
    `<path d="M4 8.5H14.5C16.4 8.5 17.5 7.4 17.5 6C17.5 4.7 16.4 3.8 15.2 3.8C14 3.8 13.2 4.5 13 5.4" stroke="#93c5fd" stroke-width="1.7" stroke-linecap="round"/>
     <path d="M3.5 12.5H18C19.8 12.5 21 13.6 21 15.1C21 16.5 19.8 17.6 18.2 17.6C16.9 17.6 16 16.8 15.7 15.8" stroke="#60a5fa" stroke-width="1.75" stroke-linecap="round"/>
     <path d="M5.5 16.5H12.5L10.8 20" stroke="#fde047" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(96,165,250,0.14)'
  ),
  vfx_tornado: wrap(
    `<path d="M4.5 5.5H19.5M6.2 9H17.8M8 12.5H16M9.5 16H14.2M11 19.5H13" stroke="#cbd5e1" stroke-width="1.9" stroke-linecap="round"/>
     <ellipse cx="12" cy="5.5" rx="7.2" ry="1.8" fill="#94a3b8" fill-opacity=".28" stroke="#e2e8f0" stroke-width="1.2"/>`,
    'rgba(148,163,184,0.14)'
  ),

  // AI Blueprint & Reference Annotations
  zone: wrap(
    `<rect x="3.5" y="4.5" width="17" height="15" rx="3" fill="#c084fc" fill-opacity=".22" stroke="#c084fc" stroke-width="1.65" stroke-dasharray="3 2"/>
     <circle cx="8" cy="9" r="1.5" fill="#d4ff3a"/><path d="M11 9H17M7.5 13.5H16.5" stroke="#e9d5ff" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(192,132,252,0.14)'
  ),
  prompt_pin: wrap(
    `<path d="M12 3.2C8.1 3.2 5 6.2 5 10C5 14.8 12 20.8 12 20.8C12 20.8 19 14.8 19 10C19 6.2 15.9 3.2 12 3.2Z" fill="#d4ff3a" fill-opacity=".24" stroke="#d4ff3a" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M12 6.8L12.9 9.1L15.2 10L12.9 10.9L12 13.2L11.1 10.9L8.8 10L11.1 9.1L12 6.8Z" fill="#d4ff3a"/>`,
    'rgba(212,255,58,0.15)'
  ),
  cam_pin: wrap(
    `<rect x="3" y="7" width="12.5" height="10" rx="2" fill="#38bdf8" fill-opacity=".24" stroke="#38bdf8" stroke-width="1.65"/>
     <path d="M15.5 10.2L21 7.4V16.6L15.5 13.8V10.2Z" fill="#38bdf8" fill-opacity=".35" stroke="#bae6fd" stroke-width="1.5" stroke-linejoin="round"/>
     <circle cx="9.2" cy="12" r="2.1" fill="#e0f2fe"/>`,
    'rgba(56,189,248,0.14)'
  ),
  scale_ref: wrap(
    `<path d="M4.5 14L6.2 9.5H17.8L19.5 14V17.5H17.5V16H6.5V17.5H4.5V14Z" fill="#f5c451" fill-opacity=".28" stroke="#f5c451" stroke-width="1.55" stroke-linejoin="round"/>
     <path d="M4.5 5.5H19.5M4.5 4V7M19.5 4V7" stroke="#d4ff3a" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(245,196,81,0.13)'
  ),
  flow_arrow: wrap(
    `<path d="M4 17.5C6.5 11.5 11 9 19 8.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" stroke-dasharray="3.2 2.2"/>
     <path d="M14.8 5.2L19.8 8.4L15.2 12.2" stroke="#d4ff3a" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(56,189,248,0.13)'
  ),

  // Greybox / Blockout Arena Landmarks
  grandstand: wrap(
    `<path d="M3.5 18.5H20.5V7.5H15.5V11H11V14.5H3.5V18.5Z" fill="#94a3b8" fill-opacity=".28" stroke="#cbd5e1" stroke-width="1.6" stroke-linejoin="round"/>
     <path d="M14.5 5H20.5V7.5" stroke="#d4ff3a" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(148,163,184,0.13)'
  ),
  gate: wrap(
    `<path d="M4.5 20V5H19.5V20M4.5 9.5H19.5" stroke="#cbd5e1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="5" width="10" height="4.5" fill="#f5c451" fill-opacity=".3"/>
     <path d="M9 5L11 9.5M13 5L15 9.5" stroke="#f5c451" stroke-width="1.5"/>`,
    'rgba(245,196,81,0.12)'
  ),
  lighttower: wrap(
    `<path d="M12 8.5V20M8.5 20H15.5M9.5 14.5L14.5 12" stroke="#94a3b8" stroke-width="1.7" stroke-linecap="round"/>
     <rect x="6" y="4" width="12" height="4.5" rx="1.2" fill="#fde047" fill-opacity=".35" stroke="#fde047" stroke-width="1.6"/>
     <circle cx="9.2" cy="6.2" r="1" fill="#fff"/><circle cx="14.8" cy="6.2" r="1" fill="#fff"/>`,
    'rgba(253,224,71,0.14)'
  ),
  fueltank: wrap(
    `<rect x="3.5" y="7" width="17" height="9" rx="4.2" fill="#ff6b4a" fill-opacity=".28" stroke="#ff7a59" stroke-width="1.65"/>
     <path d="M9.5 7V16M14.5 7V16M7 16V19.5M17 16V19.5" stroke="#ffd84d" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(255,107,74,0.14)'
  ),
  container: wrap(
    `<rect x="3.5" y="6.5" width="17" height="11" rx="1.5" fill="#fb923c" fill-opacity=".26" stroke="#fb923c" stroke-width="1.65"/>
     <path d="M7.5 6.5V17.5M11 6.5V17.5M14.5 6.5V17.5M17.5 6.5V17.5" stroke="#fed7aa" stroke-width="1.2"/>`,
    'rgba(251,146,60,0.13)'
  ),
  crane: wrap(
    `<path d="M7 20V5H19.5M7 5L14 9.5M4.5 20H10M18 5V12.5" stroke="#f5c451" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M16.5 14C16.5 15.2 18 15.5 18 14.2V12.5" stroke="#cbd5e1" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(245,196,81,0.13)'
  ),
  helipad: wrap(
    `<circle cx="12" cy="12" r="8.2" fill="#334155" stroke="#f5c451" stroke-width="1.75"/>
     <path d="M8.8 7.8V16.2M15.2 7.8V16.2M8.8 12H15.2" stroke="#ffd84d" stroke-width="2" stroke-linecap="round"/>`,
    'rgba(245,196,81,0.13)'
  ),
  garage: wrap(
    `<path d="M3.5 19.5V8.5L12 4L20.5 8.5V19.5H16.5V12H7.5V19.5H3.5Z" fill="#47d98c" fill-opacity=".22" stroke="#47d98c" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M10 15.5H14M12 13.5V17.5" stroke="#d4ff3a" stroke-width="1.6" stroke-linecap="round"/>`,
    'rgba(71,217,140,0.13)'
  ),
  safezone: wrap(
    `<circle cx="12" cy="12" r="8.2" fill="#38bdf8" fill-opacity=".14" stroke="#38bdf8" stroke-width="1.75" stroke-dasharray="3.5 2"/>
     <circle cx="12" cy="12" r="4.5" stroke="#d4ff3a" stroke-width="1.6"/>`,
    'rgba(56,189,248,0.13)'
  ),
  deathzone: wrap(
    `<rect x="4" y="4.5" width="16" height="15" rx="2.5" fill="#ff4d6d" fill-opacity=".2" stroke="#ff4d6d" stroke-width="1.7" stroke-dasharray="3 2"/>
     <path d="M9 9L15 15M15 9L9 15" stroke="#ff6b8b" stroke-width="2" stroke-linecap="round"/>`,
    'rgba(255,77,109,0.14)'
  ),
  blockout: wrap(
    `<polygon points="12,3.5 20,7.8 20,16.2 12,20.5 4,16.2 4,7.8" fill="#8fb6ff" fill-opacity=".24" stroke="#8fb6ff" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M12 12L20 7.8M12 12V20.5M12 12L4 7.8" stroke="#bae6fd" stroke-width="1.4"/>`,
    'rgba(143,182,255,0.14)'
  ),

  // Twisted Metal Combat, Spawns & Traversal
  start: wrap(
    `<path d="M6 4V20M6 5H18V13H6" stroke="#47d98c" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="6" width="3.5" height="3" fill="#47d98c"/><rect x="13.5" y="6" width="3.5" height="3" fill="#47d98c"/><rect x="10.5" y="9" width="3" height="3" fill="#f1f2f4"/>`,
    'rgba(71,217,140,0.12)'
  ),
  finish: wrap(
    `<path d="M6 4V20M6 5H18V13H6" stroke="#f1f2f4" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="6" width="3.5" height="3" fill="#f1f2f4"/><rect x="13.5" y="6" width="3.5" height="3" fill="#f1f2f4"/><rect x="10.5" y="9" width="3" height="3" fill="#f1f2f4"/>`,
    'rgba(241,242,244,0.10)'
  ),
  spawn: wrap(
    `<circle cx="12" cy="12" r="8" fill="#d4ff3a" fill-opacity=".14" stroke="#d4ff3a" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#d4ff3a"/>`,
    'rgba(212,255,58,0.13)'
  ),
  sprace: wrap(
    `<circle cx="12" cy="12" r="8" fill="#2fae62" fill-opacity=".14" stroke="#2fae62" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#2fae62"/>`,
    'rgba(47,174,98,0.13)'
  ),
  sparena: wrap(
    `<circle cx="12" cy="12" r="8" fill="#e0402f" fill-opacity=".14" stroke="#e0402f" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#e0402f"/>`,
    'rgba(224,64,47,0.13)'
  ),
  spworld: wrap(
    `<circle cx="12" cy="12" r="8" fill="#2f8fe0" fill-opacity=".14" stroke="#2f8fe0" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#2f8fe0"/>`,
    'rgba(47,143,224,0.13)'
  ),
  spchal: wrap(
    `<circle cx="12" cy="12" r="8" fill="#e0a21c" fill-opacity=".14" stroke="#e0a21c" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#e0a21c"/>`,
    'rgba(224,162,28,0.13)'
  ),
  boss: wrap(
    `<circle cx="12" cy="12" r="8.2" fill="#ff4d6d" fill-opacity=".18" stroke="#ff4d6d" stroke-width="1.65"/>
     <path d="M8.5 14.5C8.5 10.5 10 8.5 12 8.5C14 8.5 15.5 10.5 15.5 14.5H8.5Z" fill="#ff4d6d"/>
     <circle cx="10.5" cy="12" r="1" fill="#0d0e10"/><circle cx="13.5" cy="12" r="1" fill="#0d0e10"/>
     <path d="M9.5 16.8H14.5" stroke="#ff8fa3" stroke-width="1.6" stroke-linecap="round"/>`,
    'rgba(255,77,109,0.13)'
  ),
  weapon: wrap(
    `<circle cx="12" cy="12" r="7.5" stroke="#ff6b35" stroke-width="1.6"/>
     <path d="M12 2.8V6M12 18V21.2M2.8 12H6M18 12H21.2" stroke="#ff6b35" stroke-width="1.7" stroke-linecap="round"/>
     <circle cx="12" cy="12" r="2.8" fill="#ffd34d"/>`,
    'rgba(255,107,53,0.13)'
  ),
  heal: wrap(
    `<rect x="4" y="4" width="16" height="16" rx="4" fill="#47d98c" fill-opacity=".22" stroke="#47d98c" stroke-width="1.7"/>
     <path d="M12 7.5V16.5M7.5 12H16.5" stroke="#f1f2f4" stroke-width="2.6" stroke-linecap="round"/>`,
    'rgba(71,217,140,0.13)'
  ),
  shield: wrap(
    `<path d="M12 3.5L19 6.5V11.8C19 16.2 15.9 19.3 12 20.8C8.1 19.3 5 16.2 5 11.8V6.5L12 3.5Z" fill="#38bdf8" fill-opacity=".24" stroke="#38bdf8" stroke-width="1.75" stroke-linejoin="round"/>
     <path d="M12 6.8V17.4" stroke="#bae6fd" stroke-width="1.3" stroke-linecap="round"/>`,
    'rgba(56,189,248,0.13)'
  ),
  portal: wrap(
    `<ellipse cx="12" cy="12" rx="7.5" ry="8.5" fill="#c084fc" fill-opacity=".2" stroke="#c084fc" stroke-width="1.75"/>
     <ellipse cx="12" cy="12" rx="4" ry="5" stroke="#38bdf8" stroke-width="1.6"/>
     <circle cx="12" cy="12" r="1.6" fill="#f1f2f4"/>`,
    'rgba(192,132,252,0.13)'
  ),

  // Traps & Randomized Hazards
  rtrap: wrap(
    `<polygon points="12,3.2 20.8,19 3.2,19" fill="#f5c451" fill-opacity=".24" stroke="#f5c451" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M10.2 10.2C10.2 9.1 11 8.4 12 8.4C13 8.4 13.8 9.1 13.8 10.1C13.8 11.2 12 11.6 12 13" stroke="#f1f2f4" stroke-width="1.7" stroke-linecap="round"/>
     <circle cx="12" cy="15.8" r="1.1" fill="#f5c451"/>`,
    'rgba(245,196,81,0.14)'
  ),
  rtrap_brush: wrap(
    `<circle cx="10.5" cy="13.5" r="5.8" fill="#ff7d5c" fill-opacity=".2" stroke="#ff7d5c" stroke-width="1.6" stroke-dasharray="2.5 2"/>
     <path d="M16 4.5L17 7.2L19.8 8.2L17 9.2L16 12L15 9.2L12.2 8.2L15 7.2L16 4.5Z" fill="#d4ff3a"/>
     <circle cx="9" cy="13" r="1.3" fill="#ff6b6b"/><circle cx="12.5" cy="15" r="1.3" fill="#f5c451"/>`,
    'rgba(255,125,92,0.13)'
  ),
  saw: wrap(
    `<circle cx="12" cy="12" r="7.5" fill="#cbd5e1" fill-opacity=".26" stroke="#e2e8f0" stroke-width="1.7" stroke-dasharray="2.6 1.5"/>
     <circle cx="12" cy="12" r="4.2" stroke="#94a3b8" stroke-width="1.4"/>
     <circle cx="12" cy="12" r="2" fill="#ef4444"/>`,
    'rgba(203,213,225,0.10)'
  ),
  laser: wrap(
    `<rect x="3.5" y="6" width="3.5" height="12" rx="1" fill="#64748b"/>
     <rect x="17" y="6" width="3.5" height="12" rx="1" fill="#64748b"/>
     <path d="M7 9H17M7 12H17M7 15H17" stroke="#ff3b3b" stroke-width="1.9" stroke-linecap="round"/>`,
    'rgba(255,59,59,0.12)'
  ),
  ball: wrap(
    `<path d="M5 18.5L19 5.5" stroke="#8a6d52" stroke-width="4.5" stroke-linecap="round"/>
     <circle cx="5.5" cy="18" r="3" fill="#8c2f22" stroke="#e0a21c" stroke-width="1.5"/>
     <circle cx="18.5" cy="6" r="3" fill="#4a3560" stroke="#b07ae0" stroke-width="1.5"/>
     <circle cx="12" cy="12" r="2.4" fill="#d9dee2"/>`,
    'rgba(224,162,28,0.10)'
  ),
  turnl: wrap(
    `<rect x="3" y="6.5" width="18" height="8.5" rx="1.2" fill="#2f2a3d" stroke="#e0b92c" stroke-width="1.4"/>
     <path d="M9 8.5L6.5 10.75L9 13M13.5 8.5L11 10.75L13.5 13M18 8.5L15.5 10.75L18 13" stroke="#ffe23a" stroke-width="1.6" stroke-linejoin="round" fill="none"/>
     <path d="M7.5 15V19.5M16.5 15V19.5" stroke="#e0b92c" stroke-width="1.6"/>`,
    'rgba(255,226,58,0.10)'
  ),
  turnr: wrap(
    `<rect x="3" y="6.5" width="18" height="8.5" rx="1.2" fill="#2f2a3d" stroke="#e0b92c" stroke-width="1.4"/>
     <path d="M6 8.5L8.5 10.75L6 13M10.5 8.5L13 10.75L10.5 13M15 8.5L17.5 10.75L15 13" stroke="#ffe23a" stroke-width="1.6" stroke-linejoin="round" fill="none"/>
     <path d="M7.5 15V19.5M16.5 15V19.5" stroke="#e0b92c" stroke-width="1.6"/>`,
    'rgba(255,226,58,0.10)'
  ),
  thorns: wrap(
    `<path d="M4 18.5L7 8.5L10 18.5M9 18.5L12 6.5L15 18.5M14 18.5L17 8.5L20 18.5" fill="#e4c491" fill-opacity=".3" stroke="#e4c491" stroke-width="1.6" stroke-linejoin="round"/>`,
    'rgba(228,196,145,0.11)'
  ),
  cata: wrap(
    `<path d="M4 18H19M7 18V12.5M14 18V12.5M6.5 14L17 6.5" stroke="#c89054" stroke-width="1.8" stroke-linecap="round"/>
     <circle cx="17.5" cy="6.5" r="2.6" fill="#64748b" stroke="#cbd5e1" stroke-width="1.2"/>`,
    'rgba(200,144,84,0.11)'
  ),
  mine: wrap(
    `<circle cx="12" cy="12" r="6" fill="#3f444d" stroke="#9ca3af" stroke-width="1.6"/>
     <path d="M12 3.5V6M12 18V20.5M3.5 12H6M18 12H20.5M6 6L7.8 7.8M16.2 16.2L18 18M18 6L16.2 7.8M7.8 16.2L6 18" stroke="#cbd5e1" stroke-width="1.5" stroke-linecap="round"/>
     <circle cx="12" cy="12" r="2.4" fill="#ff3b3b"/>`,
    'rgba(255,59,59,0.12)'
  ),
  flame: wrap(
    `<path d="M12 3.5C15.5 7.5 18 10.6 18 14.2C18 17.5 15.3 20 12 20C8.7 20 6 17.5 6 14.2C6 11.4 7.7 9 9.5 7.2C9.5 9.2 10.6 10.2 11.5 10.5C11 8 11.3 5.8 12 3.5Z" fill="#ff7a29" fill-opacity=".35" stroke="#ff7a29" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M12 12.2C13.6 14 14.2 15.2 14.2 16.5C14.2 17.8 13.2 18.8 12 18.8C10.8 18.8 9.8 17.8 9.8 16.5C9.8 15.2 10.6 13.8 12 12.2Z" fill="#ffd34d"/>`,
    'rgba(255,122,41,0.13)'
  ),
  crusher: wrap(
    `<path d="M4.5 19.5V5.5H19.5V19.5" stroke="#94a3b8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="8" width="10" height="5.5" rx="1" fill="#f5c451" fill-opacity=".32" stroke="#f5c451" stroke-width="1.5"/>
     <path d="M8.5 13.5L9.5 15.8L10.5 13.5M11.2 13.5L12 15.8L12.8 13.5M13.5 13.5L14.5 15.8L15.5 13.5" stroke="#ff6b6b" stroke-width="1.4" stroke-linejoin="round"/>`,
    'rgba(245,196,81,0.12)'
  ),
  hazard: wrap(
    `<ellipse cx="12" cy="14.5" rx="8.5" ry="5" fill="#84cc16" fill-opacity=".28" stroke="#a3e635" stroke-width="1.65"/>
     <circle cx="9" cy="13.5" r="1.4" fill="#d4ff3a"/><circle cx="14.5" cy="15" r="1.1" fill="#d4ff3a"/>
     <path d="M9.5 8.5C9.5 7 10.5 6.5 10.5 5M14 9.5C14 8 15 7.5 15 6" stroke="#a3e635" stroke-width="1.5" stroke-linecap="round"/>`,
    'rgba(163,230,53,0.12)'
  ),

  // Easter Eggs & Secrets
  easter: wrap(
    `<path d="M12 3.5C15.5 3.5 18 9.2 18 14C18 17.8 15.4 20.5 12 20.5C8.6 20.5 6 17.8 6 14C6 9.2 8.5 3.5 12 3.5Z" fill="#ffd84d" fill-opacity=".32" stroke="#ffd84d" stroke-width="1.75"/>
     <path d="M6.8 12.2L9.5 14L12 12L14.5 14L17.2 12.2" stroke="#fff3a8" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
     <circle cx="18.8" cy="5.5" r="1.4" fill="#d4ff3a"/>`,
    'rgba(255,216,77,0.14)'
  ),
  secretwall: wrap(
    `<rect x="3.5" y="5.5" width="17" height="13" rx="1.5" fill="#7c7388" fill-opacity=".3" stroke="#b9bbc2" stroke-width="1.5"/>
     <path d="M12.5 5.5L10.5 10L14 12.8L11.5 18.5" stroke="#ffd84d" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M10.5 10L7.5 11.2M14 12.8L17 11.8" stroke="#ffd84d" stroke-width="1.4" stroke-linecap="round"/>`,
    'rgba(255,216,77,0.11)'
  ),
  switch: wrap(
    `<rect x="4" y="15" width="16" height="4.5" rx="1.2" fill="#334155" stroke="#94a3b8" stroke-width="1.4"/>
     <path d="M12 15L16.5 6.5" stroke="#d4ff3a" stroke-width="2.2" stroke-linecap="round"/>
     <circle cx="17" cy="6" r="2.3" fill="#d4ff3a"/>`,
    'rgba(212,255,58,0.12)'
  ),

  // Pickups & Turbo
  blue: wrap(
    `<path d="M9.5 4.5H14.5V7.5L17 11V18.5C17 19.3 16.3 20 15.5 20H8.5C7.7 20 7 19.3 7 18.5V11L9.5 7.5V4.5Z" fill="#38bdf8" fill-opacity=".32" stroke="#58c4ff" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M9 4.5H15" stroke="#bae6fd" stroke-width="1.8" stroke-linecap="round"/>`,
    'rgba(88,196,255,0.12)'
  ),
  orange: wrap(
    `<path d="M9.5 4.5H14.5V7.5L17 11V18.5C17 19.3 16.3 20 15.5 20H8.5C7.7 20 7 19.3 7 18.5V11L9.5 7.5V4.5Z" fill="#fb923c" fill-opacity=".32" stroke="#ffa23d" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M9 4.5H15" stroke="#fed7aa" stroke-width="1.8" stroke-linecap="round"/>`,
    'rgba(255,162,61,0.12)'
  ),
  box: wrap(
    `<rect x="4.5" y="4.5" width="15" height="15" rx="3" fill="#a855f7" fill-opacity=".3" stroke="#c084fc" stroke-width="1.7"/>
     <path d="M9.8 9.6C9.8 8.3 10.8 7.5 12 7.5C13.3 7.5 14.2 8.3 14.2 9.5C14.2 10.8 12 11.3 12 13" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round"/>
     <circle cx="12" cy="16" r="1.1" fill="#ffffff"/>`,
    'rgba(168,85,247,0.13)'
  ),
  turbo: wrap(
    `<rect x="3.5" y="6" width="17" height="12" rx="2.5" fill="#10383d" stroke="#39f0d8" stroke-width="1.5"/>
     <path d="M7 9L10.2 12L7 15M11.2 9L14.4 12L11.2 15M15.4 9L18.6 12L15.4 15" stroke="#39f0d8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(57,240,216,0.12)'
  ),
  group: wrap(
    `<rect x="3.5" y="4.5" width="17" height="15" rx="2.5" fill="#38bdf8" fill-opacity=".14" stroke="#38bdf8" stroke-width="1.6" stroke-dasharray="3.5 2"/>
     <rect x="7" y="8" width="4.5" height="4.5" rx="1" fill="#d4ff3a"/>
     <rect x="13" y="12" width="4.5" height="4.5" rx="1" fill="#7dd3fc"/>
     <path d="M9.2 12.5V14.2H13" stroke="#e0f2fe" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>`,
    'rgba(56,189,248,0.13)'
  ),
};

export const CLIENT_ICONS = {
  claude: `<img class="brand-logo" src="./logos/claude.svg" alt="Claude Code" draggable="false">`,
  codex: `<img class="brand-logo" src="./logos/codex.svg" alt="Codex" draggable="false">`,
  antigravity: `<img class="brand-logo" src="./logos/antigravity.svg" alt="Antigravity" draggable="false">`,
};

export function toolIconHtml(id) {
  return TOOL_ICONS[id] || TOOL_ICONS.sel;
}
