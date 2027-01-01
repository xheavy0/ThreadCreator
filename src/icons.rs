//! Original ThreadCreator 24x24 vector SVG icon catalog (verbatim port of `ui/icons.js` & `ui/index.html`).

use rune::Icon;

pub static UI_UNDO: Icon = Icon { name: "ui-undo", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M9 14L4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/></g>"## };
pub static UI_REDO: Icon = Icon { name: "ui-redo", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M15 14l5-5-5-5"/><path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13"/></g>"## };
pub static UI_SAVE: Icon = Icon { name: "ui-save", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 3h11l5 5v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M7 3v5h8V3M7 21v-7h10v7"/></g>"## };
pub static UI_PLUS: Icon = Icon { name: "ui-plus", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></g>"## };
pub static UI_MINUS: Icon = Icon { name: "ui-minus", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12h12"/></g>"## };
pub static UI_CLOSE: Icon = Icon { name: "ui-close", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6L6 18M6 6l12 12"/></g>"## };
pub static UI_PANEL_LEFT: Icon = Icon { name: "ui-panel_left", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/></g>"## };
pub static UI_PANEL_BOTTOM: Icon = Icon { name: "ui-panel_bottom", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 15h18"/></g>"## };
pub static UI_PANEL_RIGHT: Icon = Icon { name: "ui-panel_right", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M15 4v16"/></g>"## };
pub static UI_SEARCH: Icon = Icon { name: "ui-search", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></g>"## };
pub static UI_GZ_ALL: Icon = Icon { name: "ui-gz_all", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d="M6 3.5l12.5 8-6 1.6 3 6.1-2.7 1.3-3-6.1L6 18.6z" fill="currentColor"/></g>"## };
pub static UI_GZ_MOVE: Icon = Icon { name: "ui-gz_move", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.5v19M2.5 12h19M9 5.5l3-3 3 3M9 18.5l3 3 3-3M18.5 9l3 3-3 3M5.5 9l-3 3 3 3"/></g>"## };
pub static UI_GZ_ROTATE: Icon = Icon { name: "ui-gz_rotate", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M20.5 12a8.5 8.5 0 1 1-2.8-6.3"/><path d="M20.8 2.8v4.4h-4.4"/></g>"## };
pub static UI_GZ_SCALE: Icon = Icon { name: "ui-gz_scale", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="12.5" width="8" height="8" rx="1"/><path d="M11 3.5h9.5V13M20.5 3.5l-8 8"/></g>"## };
pub static UI_GLOBE: Icon = Icon { name: "ui-globe", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.5"/><path d="M3.8 12h16.4M12 3.5c2.6 2.3 4 5.3 4 8.5s-1.4 6.2-4 8.5c-2.6-2.3-4-5.3-4-8.5s1.4-6.2 4-8.5z"/></g>"## };
pub static UI_LOCAL_CUBE: Icon = Icon { name: "ui-local_cube", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l8 4.5v9L12 21l-8-4.5v-9L12 3zM12 12l8-4.5M12 12v9M12 12L4 7.5"/></g>"## };
pub static UI_MAGNET: Icon = Icon { name: "ui-magnet", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4v8a6 6 0 0 0 12 0V4"/><path d="M4 4h4v3H4zM16 4h4v3h-4z"/></g>"## };
pub static UI_SYM: Icon = Icon { name: "ui-sym", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v18" stroke-dasharray="2.5 2.5"/><path d="M9 7l-5 5 5 5V7zM15 7l5 5-5 5V7z"/></g>"## };
pub static UI_EYE: Icon = Icon { name: "ui-eye", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3.8-6.5 10-6.5S22 12 22 12s-3.8 6.5-10 6.5S2 12 2 12z"/><circle cx="12" cy="12" r="3"/></g>"## };
pub static UI_EYE_OFF: Icon = Icon { name: "ui-eye_off", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3l18 18M10.6 10.6a2.5 2.5 0 0 0 2.8 2.8M6.5 6.8C4 8.5 2 12 2 12s3.8 6.5 10 6.5c2 0 3.7-.6 5.2-1.4M9.9 5.7A10.6 10.6 0 0 1 12 5.5c6.2 0 10 6.5 10 6.5a18 18 0 0 1-2.8 3.6"/></g>"## };
pub static UI_PAN: Icon = Icon { name: "ui-pan", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 12.5V6.2a1.6 1.6 0 0 1 3.2 0V11M11.2 10.5V4.6a1.6 1.6 0 0 1 3.2 0V11M14.4 11V6a1.6 1.6 0 0 1 3.2 0v8.2a6.3 6.3 0 0 1-6.3 6.3c-2.4 0-3.9-1-5.2-2.9l-2.7-4.2a1.5 1.5 0 0 1 2.4-1.8L8 13.8"/></g>"## };
pub static UI_ORTHO: Icon = Icon { name: "ui-ortho", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 4h16v16H4zM4 9.3h16M4 14.7h16M9.3 4v16M14.7 4v16"/></g>"## };
pub static UI_QUAD: Icon = Icon { name: "ui-quad", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="1.5"/><path d="M12 4v16M4 12h16"/></g>"## };
pub static UI_FIT: Icon = Icon { name: "ui-fit", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9V5a1 1 0 0 1 1-1h4M15 4h4a1 1 0 0 1 1 1v4M20 15v4a1 1 0 0 1-1 1h-4M9 20H5a1 1 0 0 1-1-1v-4"/></g>"## };
pub static UI_CAM_ADD: Icon = Icon { name: "ui-cam_add", view: 24.0, body: r##"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6.5" width="13" height="11" rx="2"/><path d="M16 10l5-3v10l-5-3v-4z"/></g>"## };
pub static UI_GROUP_ICON: Icon = Icon { name: "ui-group_icon", view: 24.0, body: r##"<g fill="none" stroke="#38bdf8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="3.5" width="17" height="17" rx="3" stroke-dasharray="3.2 2.4"/><rect x="8" y="8" width="8" height="8" rx="1.5" fill="#38bdf8" fill-opacity="0.22"/></g>"## };

// ---- MCP AI Provider Brand Logos (verbatim from assets/logos) ----
pub static LOGO_CLAUDE: Icon = Icon {
    name: "logo-claude",
    view: 24.0,
    body: r##"<path d="M4.709 15.955l4.72-2.647.08-.23-.08-.128H9.2l-.79-.048-2.698-.073-2.339-.097-2.266-.122-.571-.121L0 11.784l.055-.352.48-.321.686.06 1.52.103 2.278.158 1.652.097 2.449.255h.389l.055-.157-.134-.098-.103-.097-2.358-1.596-2.552-1.688-1.336-.972-.724-.491-.364-.462-.158-1.008.656-.722.881.06.225.061.893.686 1.908 1.476 2.491 1.833.365.304.145-.103.019-.073-.164-.274-1.355-2.446-1.446-2.49-.644-1.032-.17-.619a2.97 2.97 0 01-.104-.729L6.283.134 6.696 0l.996.134.42.364.62 1.414 1.002 2.229 1.555 3.03.456.898.243.832.091.255h.158V9.01l.128-1.706.237-2.095.23-2.695.08-.76.376-.91.747-.492.584.28.48.685-.067.444-.286 1.851-.559 2.903-.364 1.942h.212l.243-.242.985-1.306 1.652-2.064.73-.82.85-.904.547-.431h1.033l.76 1.129-.34 1.166-1.064 1.347-.881 1.142-1.264 1.7-.79 1.36.073.11.188-.02 2.856-.606 1.543-.28 1.841-.315.833.388.091.395-.328.807-1.969.486-2.309.462-3.439.813-.042.03.049.061 1.549.146.662.036h1.622l3.02.225.79.522.474.638-.079.485-1.215.62-1.64-.389-3.829-.91-1.312-.329h-.182v.11l1.093 1.068 2.006 1.81 2.509 2.33.127.578-.322.455-.34-.049-2.205-1.657-.851-.747-1.926-1.62h-.128v.17l.444.649 2.345 3.521.122 1.08-.17.353-.608.213-.668-.122-1.374-1.925-1.415-2.167-1.143-1.943-.14.08-.674 7.254-.316.37-.729.28-.607-.461-.322-.747.322-1.476.389-1.924.315-1.53.286-1.9.17-.632-.012-.042-.14.018-1.434 1.967-2.18 2.945-1.726 1.845-.414.164-.717-.37.067-.662.401-.589 2.388-3.036 1.44-1.882.93-1.086-.006-.158h-.055L4.132 18.56l-1.13.146-.487-.456.061-.746.231-.243 1.908-1.312-.006.006z" fill="#D97757" fill-rule="nonzero"/>"##,
};

pub static LOGO_CODEX: Icon = Icon {
    name: "logo-codex",
    view: 24.0,
    body: r##"<defs><linearGradient gradientUnits="userSpaceOnUse" id="lobe-icons-codex-_R_0_" x1="12" x2="12" y1="3" y2="21"><stop offset="0" stop-color="#B1A7FF"/><stop offset="0.5" stop-color="#7A9DFF"/><stop offset="1" stop-color="#3941FF"/></linearGradient></defs><path d="M19.503 0H4.496A4.496 4.496 0 000 4.496v15.007A4.496 4.496 0 004.496 24h15.007A4.496 4.496 0 0024 19.503V4.496A4.496 4.496 0 0019.503 0z" fill="#fff"/><path d="M9.064 3.344a4.578 4.578 0 012.285-.312c1 .115 1.891.54 2.673 1.275.01.01.024.017.037.021a.09.09 0 00.043 0 4.55 4.55 0 013.046.275l.047.022.116.057a4.581 4.581 0 012.188 2.399c.209.51.313 1.041.315 1.595a4.24 4.24 0 01-.134 1.223.123.123 0 00.03.115c.594.607.988 1.33 1.183 2.17.289 1.425-.007 2.71-.887 3.854l-.136.166a4.548 4.548 0 01-2.201 1.388.123.123 0 00-.081.076c-.191.551-.383 1.023-.74 1.494-.9 1.187-2.222 1.846-3.711 1.838-1.187-.006-2.239-.44-3.157-1.302a.107.107 0 00-.105-.024c-.388.125-.78.143-1.204.138a4.441 4.441 0 01-1.945-.466 4.544 4.544 0 01-1.61-1.335c-.152-.202-.303-.392-.414-.617a5.81 5.81 0 01-.37-.961 4.582 4.582 0 01-.014-2.298.124.124 0 00.006-.056.085.085 0 00-.027-.048 4.467 4.467 0 01-1.034-1.651 3.896 3.896 0 01-.251-1.192 5.189 5.189 0 01.141-1.6c.337-1.112.982-1.985 1.933-2.618.212-.141.413-.251.601-.33.215-.089.43-.164.646-.227a.098.098 0 00.065-.066 4.51 4.51 0 01.829-1.615 4.535 4.535 0 011.837-1.388zm3.482 10.565a.637.637 0 000 1.272h3.636a.637.637 0 100-1.272h-3.636zM8.462 9.23a.637.637 0 00-1.106.631l1.272 2.224-1.266 2.136a.636.636 0 101.095.649l1.454-2.455a.636.636 0 00.005-.64L8.462 9.23z" fill="url(#lobe-icons-codex-_R_0_)"/>"##,
};

pub static LOGO_ANTIGRAVITY: Icon = Icon {
    name: "logo-antigravity",
    view: 24.0,
    body: r##"<defs><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="17.587" id="lobe-icons-antigravity-1-_R_0_" width="19.838" x="-3.288" y="-11.917"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="1.117"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="38.565" id="lobe-icons-antigravity-2-_R_0_" width="38.9" x="4.251" y="-13.493"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="5.4"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="36.517" id="lobe-icons-antigravity-3-_R_0_" width="40.955" x="-21.889" y="-10.592"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="4.591"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="36.517" id="lobe-icons-antigravity-4-_R_0_" width="40.955" x="-21.889" y="-10.592"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="4.591"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="36.595" id="lobe-icons-antigravity-5-_R_0_" width="36.632" x="-19.099" y="-10.278"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="4.591"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="34.087" id="lobe-icons-antigravity-6-_R_0_" width="33.533" x=".981" y="8.758"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="4.363"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="35.276" id="lobe-icons-antigravity-7-_R_0_" width="35.978" x="-6.143" y="-21.659"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="3.954"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="46.523" id="lobe-icons-antigravity-8-_R_0_" width="45.114" x="-11.96" y="-.46"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="3.531"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="24.054" id="lobe-icons-antigravity-9-_R_0_" width="25.094" x="10.485" y=".58"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="3.159"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="30.007" id="lobe-icons-antigravity-10-_R_0_" width="33.508" x="5.833" y="-12.467"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="2.669"/></filter><filter color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" height="26.151" id="lobe-icons-antigravity-11-_R_0_" width="22.194" x="-8.355" y="-8.876"><feFlood flood-opacity="0" result="BackgroundImageFix"/><feBlend in="SourceGraphic" in2="BackgroundImageFix" result="shape"/><feGaussianBlur result="effect1_foregroundBlur_977_115" stdDeviation="3.303"/></filter><mask height="23" id="lobe-icons-antigravity-0-_R_0_" maskUnits="userSpaceOnUse" width="24" x="0" y="1"><path d="M21.751 22.607c1.34 1.005 3.35.335 1.508-1.508C17.73 15.74 18.904 1 12.037 1 5.17 1 6.342 15.74.815 21.1c-2.01 2.009.167 2.511 1.507 1.506 5.192-3.517 4.857-9.714 9.715-9.714 4.857 0 4.522 6.197 9.714 9.715z" fill="#fff"/></mask></defs><g mask="url(#lobe-icons-antigravity-0-_R_0_)"><g filter="url(#lobe-icons-antigravity-1-_R_0_)"><path d="M-1.018-3.992c-.408 3.591 2.686 6.89 6.91 7.37 4.225.48 7.98-2.043 8.387-5.633.408-3.59-2.686-6.89-6.91-7.37-4.225-.479-7.98 2.043-8.387 5.633z" fill="#FFE432"/></g><g filter="url(#lobe-icons-antigravity-2-_R_0_)"><path d="M15.269 7.747c1.058 4.557 5.691 7.374 10.348 6.293 4.657-1.082 7.575-5.653 6.516-10.21-1.058-4.556-5.691-7.374-10.348-6.292-4.657 1.082-7.575 5.653-6.516 10.21z" fill="#FC413D"/></g><g filter="url(#lobe-icons-antigravity-3-_R_0_)"><path d="M-12.443 10.804c1.338 4.703 7.36 7.11 13.453 5.378 6.092-1.733 9.947-6.95 8.61-11.652C8.282-.173 2.26-2.58-3.833-.848-9.925.884-13.78 6.1-12.443 10.804z" fill="#00B95C"/></g><g filter="url(#lobe-icons-antigravity-4-_R_0_)"><path d="M-12.443 10.804c1.338 4.703 7.36 7.11 13.453 5.378 6.092-1.733 9.947-6.95 8.61-11.652C8.282-.173 2.26-2.58-3.833-.848-9.925.884-13.78 6.1-12.443 10.804z" fill="#00B95C"/></g><g filter="url(#lobe-icons-antigravity-5-_R_0_)"><path d="M-7.608 14.703c3.352 3.424 9.126 3.208 12.896-.483 3.77-3.69 4.108-9.459.756-12.883C2.69-2.087-3.083-1.871-6.853 1.82c-3.77 3.69-4.108 9.458-.755 12.883z" fill="#00B95C"/></g><g filter="url(#lobe-icons-antigravity-6-_R_0_)"><path d="M9.932 27.617c1.04 4.482 5.384 7.303 9.7 6.3 4.316-1.002 6.971-5.448 5.93-9.93-1.04-4.483-5.384-7.304-9.7-6.301-4.316 1.002-6.971 5.448-5.93 9.93z" fill="#3186FF"/></g><g filter="url(#lobe-icons-antigravity-7-_R_0_)"><path d="M2.572-8.185C.392-3.329 2.778 2.472 7.9 4.771c5.122 2.3 11.042.227 13.222-4.63 2.18-4.855-.205-10.656-5.327-12.955-5.122-2.3-11.042-.227-13.222 4.63z" fill="#FBBC04"/></g><g filter="url(#lobe-icons-antigravity-8-_R_0_)"><path d="M-3.267 38.686c-5.277-2.072 3.742-19.117 5.984-24.83 2.243-5.712 8.34-8.664 13.616-6.592 5.278 2.071 11.533 13.482 9.29 19.195-2.242 5.713-23.613 14.298-28.89 12.227z" fill="#3186FF"/></g><g filter="url(#lobe-icons-antigravity-9-_R_0_)"><path d="M28.71 17.471c-1.413 1.649-5.1.808-8.236-1.878-3.135-2.687-4.531-6.201-3.118-7.85 1.412-1.649 5.1-.808 8.235 1.878s4.532 6.2 3.119 7.85z" fill="#749BFF"/></g><g filter="url(#lobe-icons-antigravity-10-_R_0_)"><path d="M18.163 9.077c5.81 3.93 12.502 4.19 14.946.577 2.443-3.612-.287-9.727-6.098-13.658-5.81-3.931-12.502-4.19-14.946-.577-2.443 3.612.287 9.727 6.098 13.658z" fill="#FC413D"/></g><g filter="url(#lobe-icons-antigravity-11-_R_0_)"><path d="M-.915 2.684c-1.44 3.473-.97 6.967 1.05 7.804 2.02.837 4.824-1.3 6.264-4.772 1.44-3.473.97-6.967-1.05-7.804-2.02-.837-4.824 1.3-6.264 4.772z" fill="#FFEE48"/></g></g>"##,
};

pub static TOOL_SEL: Icon = Icon { name: "tc-sel", view: 24.0, body: r##"<g fill="none"><path d="M5.5 3.5L18.5 11.4L12.6 13.1L15.4 19.2L12.8 20.4L10 14.3L5.5 17.6V3.5Z" fill="#f1f2f4" stroke="#0d0e10" stroke-width="1.2" stroke-linejoin="round"/></g>"## };
pub static TOOL_ERASE: Icon = Icon { name: "tc-erase", view: 24.0, body: r##"<g fill="none"><path d="M14.5 5.2L19.8 10.5C20.4 11.1 20.4 12.1 19.8 12.7L13.5 19H7.2L4.2 16C3.6 15.4 3.6 14.4 4.2 13.8L12.3 5.2C12.9 4.6 13.9 4.6 14.5 5.2Z" fill="#ff8a80" fill-opacity=".26" stroke="#ff8a80" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M9.5 8.2L15.8 14.5M12.5 19H20" stroke="#f1f2f4" stroke-width="1.7" stroke-linecap="round"/></g>"## };
pub static TOOL_RULE: Icon = Icon { name: "tc-rule", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="9" width="17" height="6" rx="1.5" transform="rotate(-38 12 12)" fill="#f5c451" fill-opacity=".25" stroke="#f5c451" stroke-width="1.6"/>
     <path d="M9 12.2L10.6 13.8M11.6 10.2L12.8 11.4M14 8.2L15.6 9.8" stroke="#f5c451" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_NOTE: Icon = Icon { name: "tc-note", view: 24.0, body: r##"<g fill="none"><path d="M5 4.5H19V15L14.5 19.5H5V4.5Z" fill="#ffe082" fill-opacity=".24" stroke="#ffe082" stroke-width="1.6" stroke-linejoin="round"/>
     <path d="M14.5 19.5V15H19M8.5 9H15.5M8.5 12.5H13" stroke="#ffe082" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_PEN: Icon = Icon { name: "tc-pen", view: 24.0, body: r##"<g fill="none"><path d="M4.5 18.5C6.5 9.5 10.5 15.5 13 10.5C14.8 7 17 5.5 19.5 5.5" stroke="#c89f72" stroke-width="4.4" stroke-linecap="round"/>
     <path d="M4.5 18.5C6.5 9.5 10.5 15.5 13 10.5C14.8 7 17 5.5 19.5 5.5" stroke="#f1f2f4" stroke-width="1.2" stroke-linecap="round" stroke-dasharray="2.5 2.5"/></g>"## };
pub static TOOL_ARENA: Icon = Icon { name: "tc-arena", view: 24.0, body: r##"<g fill="none"><polygon points="8.2,3.5 15.8,3.5 20.5,8.2 20.5,15.8 15.8,20.5 8.2,20.5 3.5,15.8 3.5,8.2" fill="#d4ff3a" fill-opacity=".16" stroke="#d4ff3a" stroke-width="1.75" stroke-linejoin="round"/>
     <polygon points="9.6,7 14.4,7 17,9.6 17,14.4 14.4,17 9.6,17 7,14.4 7,9.6" stroke="#f1f2f4" stroke-width="1.2" stroke-dasharray="2 2"/>
     <circle cx="12" cy="12" r="2" fill="#d4ff3a"/></g>"## };
pub static TOOL_WALL: Icon = Icon { name: "tc-wall", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="7" width="17" height="10" rx="1.5" fill="#94a3b8" fill-opacity=".22" stroke="#cbd5e1" stroke-width="1.6"/>
     <path d="M3.5 12H20.5M9.5 7V12M15.5 7V12M6.5 12V17M12.5 12V17M18 12V17" stroke="#cbd5e1" stroke-width="1.3"/></g>"## };
pub static TOOL_FIELD: Icon = Icon { name: "tc-field", view: 24.0, body: r##"<g fill="none"><ellipse cx="12" cy="13" rx="8.5" ry="6" fill="#63b353" fill-opacity=".3" stroke="#7dd869" stroke-width="1.6"/>
     <path d="M8.5 14.5L7.5 10.5M8.5 14.5L10 11M13 15L12.5 10M13 15L15 11.2M16.5 14L17 11" stroke="#b6f086" stroke-width="1.4" stroke-linecap="round"/></g>"## };
pub static TOOL_VERGE: Icon = Icon { name: "tc-verge", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="4" width="17" height="16" rx="2.5" fill="#5d9c48" fill-opacity=".3" stroke="#7dd869" stroke-width="1.4"/>
     <rect x="9" y="4" width="6" height="16" fill="#a88b68"/>
     <path d="M12 6.5V9.5M12 12V15M12 17V18.5" stroke="#f1f2f4" stroke-width="1.2" stroke-linecap="round"/></g>"## };
pub static TOOL_ANG: Icon = Icon { name: "tc-ang", view: 24.0, body: r##"<g fill="none"><path d="M4 18.5H12L19.5 6" stroke="#c89f72" stroke-width="4" stroke-linejoin="miter"/>
     <path d="M4 18.5H12L19.5 6" stroke="#f1f2f4" stroke-width="1.1" stroke-dasharray="2.5 2.5"/>
     <circle cx="12" cy="18.5" r="2.4" fill="#ff7d5c" stroke="#f1f2f4" stroke-width="1"/></g>"## };
pub static TOOL_ARC: Icon = Icon { name: "tc-arc", view: 24.0, body: r##"<g fill="none"><path d="M5.5 20V13C5.5 8.5 8.5 5.5 13 5.5H20" stroke="#c89f72" stroke-width="4"/>
     <path d="M5.5 20V13C5.5 8.5 8.5 5.5 13 5.5H20" stroke="#f1f2f4" stroke-width="1.1" stroke-dasharray="2.5 2.5"/></g>"## };
pub static TOOL_PLR: Icon = Icon { name: "tc-plr", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="6" width="17" height="12" fill="#8c9399" fill-opacity=".45" stroke="#c9d0d6" stroke-width="1.7"/>
     <path d="M3.5 12H20.5M9.2 6V18M14.8 6V18" stroke="#c9d0d6" stroke-width="1" stroke-opacity=".6"/></g>"## };
pub static TOOL_PLO: Icon = Icon { name: "tc-plo", view: 24.0, body: r##"<g fill="none"><ellipse cx="12" cy="12" rx="8.8" ry="6.4" fill="#8c9399" fill-opacity=".45" stroke="#c9d0d6" stroke-width="1.7"/>
     <ellipse cx="12" cy="12" rx="4.6" ry="3.2" stroke="#c9d0d6" stroke-width="1" stroke-opacity=".6"/></g>"## };
pub static TOOL_FENCE: Icon = Icon { name: "tc-fence", view: 24.0, body: r##"<g fill="none"><path d="M3.5 9.5H20.5M3.5 14.5H20.5" stroke="#f2c46b" stroke-width="2"/>
     <path d="M6 5.5V19M12 5.5V19M18 5.5V19" stroke="#c08a4c" stroke-width="2.6" stroke-linecap="round"/></g>"## };
pub static TOOL_RING: Icon = Icon { name: "tc-ring", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="7.5" stroke="#c89f72" stroke-width="3.6"/>
     <circle cx="12" cy="12" r="7.5" stroke="#f1f2f4" stroke-width="1.1" stroke-dasharray="2.5 2.5"/></g>"## };
pub static TOOL_JOIN: Icon = Icon { name: "tc-join", view: 24.0, body: r##"<g fill="none"><path d="M4.5 17.5C9.5 17.5 10.5 11 14 10.5" stroke="#c89f72" stroke-width="3.2" stroke-linecap="round"/>
     <circle cx="16.5" cy="9" r="4" stroke="#c89f72" stroke-width="2.4"/>
     <circle cx="4.5" cy="17.5" r="2.3" fill="#d4ff3a"/>
     <circle cx="12.5" cy="10.8" r="2.3" fill="#d4ff3a"/></g>"## };
pub static TOOL_WID: Icon = Icon { name: "tc-wid", view: 24.0, body: r##"<g fill="none"><rect x="9.2" y="4" width="5.6" height="16" rx="1" fill="#c89f72" fill-opacity=".85"/>
     <path d="M3.5 12H7.5M3.5 12L5.8 9.7M3.5 12L5.8 14.3M20.5 12H16.5M20.5 12L18.2 9.7M20.5 12L18.2 14.3" stroke="#f1f2f4" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_BLOCK: Icon = Icon { name: "tc-block", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="7" width="17" height="5.5" rx="1.2" fill="#f1f2f4" stroke="#ff5c4d" stroke-width="1.4"/>
     <path d="M6 12.5L8.5 7M11 12.5L13.5 7M16 12.5L18.5 7" stroke="#ff4b3a" stroke-width="2.2"/>
     <path d="M6.5 12.5V18.5M17.5 12.5V18.5" stroke="#b9bbc2" stroke-width="1.8" stroke-linecap="round"/></g>"## };
pub static TOOL_UP: Icon = Icon { name: "tc-up", view: 24.0, body: r##"<g fill="none"><path d="M4 18.5H20V6.5L4 18.5Z" fill="#ff9a4d" fill-opacity=".28" stroke="#ff9a4d" stroke-width="1.75" stroke-linejoin="round"/>
     <path d="M7.5 12L12.5 8.2M12.5 8.2H9.5M12.5 8.2V11" stroke="#ffd2a8" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_DOWN: Icon = Icon { name: "tc-down", view: 24.0, body: r##"<g fill="none"><path d="M20 18.5H4V6.5L20 18.5Z" fill="#58b7ff" fill-opacity=".28" stroke="#58b7ff" stroke-width="1.75" stroke-linejoin="round"/>
     <path d="M11.5 8.2L16.5 12M16.5 12H13.5M16.5 12V9.2" stroke="#bae2ff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_GAP: Icon = Icon { name: "tc-gap", view: 24.0, body: r##"<g fill="none"><path d="M3 18.5V13.5L9.5 11.5V18.5H3ZM14.5 18.5V13.5H21V18.5H14.5Z" fill="#a88b68" fill-opacity=".8"/>
     <path d="M6.5 10.5C9.2 5.5 14.8 5.5 17.5 10.5" stroke="#ff5470" stroke-width="1.8" stroke-linecap="round" stroke-dasharray="2.5 2"/>
     <path d="M15.4 10.5H17.8V8.1" stroke="#ff5470" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_DROP: Icon = Icon { name: "tc-drop", view: 24.0, body: r##"<g fill="none"><path d="M3.5 18.5V9H12V14.5H20.5V18.5H3.5Z" fill="#a88b68" fill-opacity=".75" stroke="#d774ff" stroke-width="1.4" stroke-linejoin="round"/>
     <path d="M16.2 6V11.8M16.2 11.8L13.7 9.4M16.2 11.8L18.7 9.4" stroke="#d774ff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_DIP: Icon = Icon { name: "tc-dip", view: 24.0, body: r##"<g fill="none"><path d="M3 10.5C7 10.5 8 16.5 12 16.5C16 16.5 17 10.5 21 10.5V19H3V10.5Z" fill="#4fd0c4" fill-opacity=".28" stroke="#4fd0c4" stroke-width="1.7" stroke-linejoin="round"/></g>"## };
pub static TOOL_HUMP: Icon = Icon { name: "tc-hump", view: 24.0, body: r##"<g fill="none"><path d="M3 17C7 17 8 8.5 12 8.5C16 8.5 17 17 21 17H3Z" fill="#e6c14d" fill-opacity=".28" stroke="#e6c14d" stroke-width="1.7" stroke-linejoin="round"/></g>"## };
pub static TOOL_KICK: Icon = Icon { name: "tc-kick", view: 24.0, body: r##"<g fill="none"><path d="M3.5 17.5L19 7.5V17.5H3.5Z" fill="#ffd34d" fill-opacity=".3" stroke="#ffd34d" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M19 7.5V17.5" stroke="#ff6b35" stroke-width="2.4" stroke-linecap="round"/>
     <path d="M8.5 15.5L14 12" stroke="#ffd34d" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_TL: Icon = Icon { name: "tc-tl", view: 24.0, body: r##"<g fill="none"><path d="M4 17.5L20 17.5L20 7.5L4 17.5Z" fill="#ffd9f0" fill-opacity=".25" stroke="#ffd9f0" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M19.5 7.5V17.5" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/></g>"## };
pub static TOOL_TR: Icon = Icon { name: "tc-tr", view: 24.0, body: r##"<g fill="none"><path d="M20 17.5L4 17.5L4 7.5L20 17.5Z" fill="#c9e4ff" fill-opacity=".25" stroke="#c9e4ff" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M4.5 7.5V17.5" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/></g>"## };
pub static TOOL_JPAD: Icon = Icon { name: "tc-jpad", view: 24.0, body: r##"<g fill="none"><rect x="4" y="14.5" width="16" height="4.5" rx="1.5" fill="#133d38" stroke="#39f0d8" stroke-width="1.6"/>
     <path d="M7.5 11.5L12 7L16.5 11.5M8.5 7.5L12 4L15.5 7.5" stroke="#d4ff3a" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_BRW: Icon = Icon { name: "tc-brw", view: 24.0, body: r##"<g fill="none"><rect x="3" y="9" width="18" height="3" rx="1" fill="#d59a5b"/>
     <path d="M6.5 12V19M12 12V19M17.5 12V19M4.5 9V6.5M19.5 9V6.5M4.5 7H19.5" stroke="#d59a5b" stroke-width="1.6" stroke-linecap="round"/></g>"## };
pub static TOOL_BRL: Icon = Icon { name: "tc-brl", view: 24.0, body: r##"<g fill="none"><path d="M3 13H21M5 13V18.5M9.5 13V18.5M14.5 13V18.5M19 13V18.5" stroke="#c98a4a" stroke-width="1.6" stroke-linecap="round"/>
     <path d="M3 13C7 6.5 17 6.5 21 13" stroke="#e5b175" stroke-width="1.6" stroke-linecap="round"/></g>"## };
pub static TOOL_BRS: Icon = Icon { name: "tc-brs", view: 24.0, body: r##"<g fill="none"><path d="M3.5 18.5V8H20.5V18.5H16.5C16.5 15.2 14.6 13.2 12 13.2C9.4 13.2 7.5 15.2 7.5 18.5H3.5Z" fill="#b9c2c6" fill-opacity=".3" stroke="#cbd5e1" stroke-width="1.6" stroke-linejoin="round"/></g>"## };
pub static TOOL_TUN: Icon = Icon { name: "tc-tun", view: 24.0, body: r##"<g fill="none"><path d="M4 19V12C4 7.6 7.6 4 12 4C16.4 4 20 7.6 20 12V19H16V12.5C16 10.3 14.2 8.5 12 8.5C9.8 8.5 8 10.3 8 12.5V19H4Z" fill="#8d86c9" fill-opacity=".3" stroke="#a69fe0" stroke-width="1.6" stroke-linejoin="round"/></g>"## };
pub static TOOL_MOUNT: Icon = Icon { name: "tc-mount", view: 24.0, body: r##"<g fill="none"><path d="M2.5 19.5L9.5 6.5L14.2 13.5L16.8 10L21.5 19.5H2.5Z" fill="#94a3b8" fill-opacity=".28" stroke="#cbd5e1" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M7.2 10.8L9.5 6.5L11.7 10L9.8 11.2L8.4 10L7.2 10.8Z" fill="#f8fafc"/></g>"## };
pub static TOOL_ROCK: Icon = Icon { name: "tc-rock", view: 24.0, body: r##"<g fill="none"><polygon points="4,18.5 6.5,10.5 12.5,7 18.5,11 20.5,18.5" fill="#7c8794" fill-opacity=".34" stroke="#a3b1bf" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M12.5 7L11 13.5L18.5 11M11 13.5L13.5 18.5" stroke="#a3b1bf" stroke-width="1.2"/></g>"## };
pub static TOOL_BLDG: Icon = Icon { name: "tc-bldg", view: 24.0, body: r##"<g fill="none"><path d="M5 20V5.5L12 3.5L19 5.5V20H5Z" fill="#8fb6ff" fill-opacity=".2" stroke="#8fb6ff" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M8.5 8.5H10.5M13.5 8.5H15.5M8.5 12H10.5M13.5 12H15.5M10.5 20V16H13.5V20" stroke="#d4ff3a" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_BUNKER: Icon = Icon { name: "tc-bunker", view: 24.0, body: r##"<g fill="none"><path d="M3.5 18.5L6.5 9.5H17.5L20.5 18.5H3.5Z" fill="#9ca3af" fill-opacity=".28" stroke="#d1d5db" stroke-width="1.65" stroke-linejoin="round"/>
     <rect x="8" y="12.5" width="8" height="2.4" rx=".8" fill="#0d0e10" stroke="#f5c451" stroke-width="1.1"/></g>"## };
pub static TOOL_PINE: Icon = Icon { name: "tc-pine", view: 24.0, body: r##"<g fill="none"><path d="M12 3.5L6.5 11H9.5L5.5 16.5H18.5L14.5 11H17.5L12 3.5Z" fill="#47d98c" fill-opacity=".28" stroke="#47d98c" stroke-width="1.6" stroke-linejoin="round"/>
     <path d="M12 16.5V20.5" stroke="#b27a43" stroke-width="2" stroke-linecap="round"/></g>"## };
pub static TOOL_RIVER: Icon = Icon { name: "tc-river", view: 24.0, body: r##"<g fill="none"><path d="M3.5 16.5C6.5 11.5 9.5 15 12.5 11.5C15 8.5 17.5 6.5 20.5 7.5" stroke="#22b8ff" stroke-width="4.6" stroke-linecap="round"/>
     <path d="M5 16C7.8 12.2 10 14.6 12.8 11.5C15 9.2 17.4 7.6 19.6 8" stroke="#bae6fd" stroke-width="1.2" stroke-linecap="round" stroke-dasharray="3 2.5"/></g>"## };
pub static TOOL_POOL: Icon = Icon { name: "tc-pool", view: 24.0, body: r##"<g fill="none"><path d="M4 12.5C3.2 8.4 7 6.6 10.2 7.4C13 8.1 14.4 5.6 17.6 6.8C21.4 8.2 21.2 13.2 18.6 15.4C16.2 17.5 14.4 16.4 11.6 17.8C8 19.5 4.8 16.8 4 12.5Z" fill="#ff7a2e" fill-opacity=".34" stroke="#ff9a4d" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M8 11.6C9.4 10.6 10.6 12.6 12 11.6C13.4 10.6 14.6 12.6 16 11.6M9.6 14.6C10.6 13.9 11.6 15.3 12.8 14.6" stroke="#ffd34d" stroke-width="1.3" stroke-linecap="round"/></g>"## };
pub static TOOL_ROCK_BRUSH: Icon = Icon { name: "tc-rock_brush", view: 24.0, body: r##"<g fill="none"><polygon points="3.5,18.5 5,13.5 9,12 12,14.5 12.5,18.5" fill="#7c8794" fill-opacity=".34" stroke="#a3b1bf" stroke-width="1.5" stroke-linejoin="round"/>
     <polygon points="14,19.5 15,16.5 18,15.8 20.5,17.6 20.8,19.5" fill="#7c8794" fill-opacity=".34" stroke="#a3b1bf" stroke-width="1.4" stroke-linejoin="round"/>
     <path d="M20 4L14.6 9.4" stroke="#d4ff3a" stroke-width="2.2" stroke-linecap="round"/><path d="M14.8 9.2C12.6 8.8 11.4 10.2 11.2 12C13 12 14.8 11.4 14.8 9.2Z" fill="#d4ff3a"/></g>"## };
pub static TOOL_WFALL: Icon = Icon { name: "tc-wfall", view: 24.0, body: r##"<g fill="none"><path d="M3.5 6.5H11V17.5H20.5" stroke="#22b8ff" stroke-width="4" stroke-linejoin="round"/>
     <path d="M9.8 8V16M12.2 8V16" stroke="#f1f2f4" stroke-width="1.2" stroke-dasharray="2.5 1.8"/>
     <circle cx="13.6" cy="17.6" r="1.7" fill="#f1f2f4"/><circle cx="16.4" cy="18.2" r="1.2" fill="#e0f2fe"/></g>"## };
pub static TOOL_WATERFALL: Icon = Icon { name: "tc-waterfall", view: 24.0, body: r##"<g fill="none"><path d="M4.5 5H13.5V16.5" stroke="#38bdf8" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M9.5 5V16M13.5 7V16.5" stroke="#e0f2fe" stroke-width="1.3" stroke-linecap="round" stroke-dasharray="2.5 2"/>
     <ellipse cx="13.5" cy="18.2" rx="6.5" ry="2.4" fill="#38bdf8" fill-opacity=".35" stroke="#bae6fd" stroke-width="1.4"/></g>"## };
pub static TOOL_WET: Icon = Icon { name: "tc-wet", view: 24.0, body: r##"<g fill="none"><path d="M12 3.8C12 3.8 6.2 10.6 6.2 14.4C6.2 17.6 8.8 20.2 12 20.2C15.2 20.2 17.8 17.6 17.8 14.4C17.8 10.6 12 3.8 12 3.8Z" fill="#38bdf8" fill-opacity=".32" stroke="#38bdf8" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M9.4 14.6C9.4 16 10.5 17 11.8 17" stroke="#e0f2fe" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_ICE: Icon = Icon { name: "tc-ice", view: 24.0, body: r##"<g fill="none"><path d="M12 3.5V20.5M4.6 7.8L19.4 16.2M19.4 7.8L4.6 16.2" stroke="#a5f3fc" stroke-width="1.7" stroke-linecap="round"/>
     <path d="M9.8 5.2L12 7.2L14.2 5.2M9.8 18.8L12 16.8L14.2 18.8M5.2 10.4L7.6 9.6L7.2 7.2M18.8 13.6L16.4 14.4L16.8 16.8" stroke="#e0f2fe" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_CAVE: Icon = Icon { name: "tc-cave", view: 24.0, body: r##"<g fill="none"><path d="M2.5 19.5L6 8.5L12 4.5L18.5 8.5L21.5 19.5H16.2C16.2 15.2 14.5 12.2 12 12.2C9.5 12.2 7.8 15.2 7.8 19.5H2.5Z" fill="#64748b" fill-opacity=".35" stroke="#cbd5e1" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M9.8 12.8L10.6 15.2L11.5 12.5M12.6 12.5L13.5 14.8L14.2 12.8" stroke="#94a3b8" stroke-width="1.2" stroke-linejoin="round"/></g>"## };
pub static TOOL_MINESHAFT: Icon = Icon { name: "tc-mineshaft", view: 24.0, body: r##"<g fill="none"><path d="M5 19.5V7H19V19.5" stroke="#d99654" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M7.5 19.5V9.5H16.5V19.5Z" fill="#0d0e10" fill-opacity=".85" stroke="#a8703b" stroke-width="1.3"/>
     <path d="M12 9.5V12.2" stroke="#f5c451" stroke-width="1.4"/><circle cx="12" cy="13.4" r="1.8" fill="#ffd84d"/>
     <path d="M9.2 19.5L10.2 16.2M14.8 19.5L13.8 16.2M9.4 18H14.6" stroke="#cbd5e1" stroke-width="1.2" stroke-linecap="round"/></g>"## };
pub static TOOL_RAIL: Icon = Icon { name: "tc-rail", view: 24.0, body: r##"<g fill="none"><path d="M7 4V20M17 4V20" stroke="#cbd5e1" stroke-width="2" stroke-linecap="round"/>
     <path d="M4.5 6.5H19.5M4.5 10.2H19.5M4.5 13.8H19.5M4.5 17.5H19.5" stroke="#b27a43" stroke-width="1.8" stroke-linecap="round"/></g>"## };
pub static TOOL_TRAIN: Icon = Icon { name: "tc-train", view: 24.0, body: r##"<g fill="none"><rect x="5" y="4.5" width="14" height="12.5" rx="2.5" fill="#ff6b4a" fill-opacity=".26" stroke="#ff8866" stroke-width="1.65"/>
     <rect x="7.5" y="7.2" width="9" height="4.2" rx="1" fill="#38bdf8" fill-opacity=".45" stroke="#bae6fd" stroke-width="1.1"/>
     <circle cx="8.5" cy="14.2" r="1.2" fill="#ffd84d"/><circle cx="15.5" cy="14.2" r="1.2" fill="#ffd84d"/>
     <path d="M7.5 17L5.5 20.5M16.5 17L18.5 20.5M6.5 19H17.5" stroke="#cbd5e1" stroke-width="1.6" stroke-linecap="round"/></g>"## };
pub static TOOL_VFX_RAIN: Icon = Icon { name: "tc-vfx_rain", view: 24.0, body: r##"<g fill="none"><path d="M6.8 13H17.2C19 13 20.2 11.7 20.2 10C20.2 8.4 19 7.2 17.4 7.1C16.8 5 14.9 3.6 12.6 3.6C10.1 3.6 8 5.4 7.7 7.8C5.6 8 4 9.5 4 11.4C4 12.3 5.2 13 6.8 13Z" fill="#60a5fa" fill-opacity=".24" stroke="#93c5fd" stroke-width="1.5" stroke-linejoin="round"/>
     <path d="M8.5 15.5L7.2 19.5M12.5 15.5L11.2 19.5M16.5 15.5L15.2 19.5" stroke="#38bdf8" stroke-width="1.8" stroke-linecap="round"/></g>"## };
pub static TOOL_VFX_SNOW: Icon = Icon { name: "tc-vfx_snow", view: 24.0, body: r##"<g fill="none"><path d="M6.8 12.5H17.2C19 12.5 20.2 11.3 20.2 9.6C20.2 8 19 6.8 17.4 6.7C16.8 4.8 14.9 3.5 12.6 3.5C10.1 3.5 8 5.2 7.7 7.5C5.6 7.7 4 9.1 4 10.9C4 11.9 5.2 12.5 6.8 12.5Z" fill="#e0f2fe" fill-opacity=".22" stroke="#bae6fd" stroke-width="1.5" stroke-linejoin="round"/>
     <circle cx="8" cy="16" r="1.2" fill="#e0f2fe"/><circle cx="12" cy="18.2" r="1.3" fill="#a5f3fc"/><circle cx="16" cy="16" r="1.2" fill="#e0f2fe"/><circle cx="10" cy="19.8" r="1" fill="#e0f2fe"/></g>"## };
pub static TOOL_VFX_LIGHTNING: Icon = Icon { name: "tc-vfx_lightning", view: 24.0, body: r##"<g fill="none"><path d="M13.8 3L6.2 13H11.8L10.2 21L17.8 11H12.2L13.8 3Z" fill="#fde047" fill-opacity=".35" stroke="#fde047" stroke-width="1.65" stroke-linejoin="round"/></g>"## };
pub static TOOL_VFX_STORM: Icon = Icon { name: "tc-vfx_storm", view: 24.0, body: r##"<g fill="none"><path d="M4 8.5H14.5C16.4 8.5 17.5 7.4 17.5 6C17.5 4.7 16.4 3.8 15.2 3.8C14 3.8 13.2 4.5 13 5.4" stroke="#93c5fd" stroke-width="1.7" stroke-linecap="round"/>
     <path d="M3.5 12.5H18C19.8 12.5 21 13.6 21 15.1C21 16.5 19.8 17.6 18.2 17.6C16.9 17.6 16 16.8 15.7 15.8" stroke="#60a5fa" stroke-width="1.75" stroke-linecap="round"/>
     <path d="M5.5 16.5H12.5L10.8 20" stroke="#fde047" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_VFX_TORNADO: Icon = Icon { name: "tc-vfx_tornado", view: 24.0, body: r##"<g fill="none"><path d="M4.5 5.5H19.5M6.2 9H17.8M8 12.5H16M9.5 16H14.2M11 19.5H13" stroke="#cbd5e1" stroke-width="1.9" stroke-linecap="round"/>
     <ellipse cx="12" cy="5.5" rx="7.2" ry="1.8" fill="#94a3b8" fill-opacity=".28" stroke="#e2e8f0" stroke-width="1.2"/></g>"## };
pub static TOOL_ZONE: Icon = Icon { name: "tc-zone", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="4.5" width="17" height="15" rx="3" fill="#c084fc" fill-opacity=".22" stroke="#c084fc" stroke-width="1.65" stroke-dasharray="3 2"/>
     <circle cx="8" cy="9" r="1.5" fill="#d4ff3a"/><path d="M11 9H17M7.5 13.5H16.5" stroke="#e9d5ff" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_PROMPT_PIN: Icon = Icon { name: "tc-prompt_pin", view: 24.0, body: r##"<g fill="none"><path d="M12 3.2C8.1 3.2 5 6.2 5 10C5 14.8 12 20.8 12 20.8C12 20.8 19 14.8 19 10C19 6.2 15.9 3.2 12 3.2Z" fill="#d4ff3a" fill-opacity=".24" stroke="#d4ff3a" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M12 6.8L12.9 9.1L15.2 10L12.9 10.9L12 13.2L11.1 10.9L8.8 10L11.1 9.1L12 6.8Z" fill="#d4ff3a"/></g>"## };
pub static TOOL_CAM_PIN: Icon = Icon { name: "tc-cam_pin", view: 24.0, body: r##"<g fill="none"><rect x="3" y="7" width="12.5" height="10" rx="2" fill="#38bdf8" fill-opacity=".24" stroke="#38bdf8" stroke-width="1.65"/>
     <path d="M15.5 10.2L21 7.4V16.6L15.5 13.8V10.2Z" fill="#38bdf8" fill-opacity=".35" stroke="#bae6fd" stroke-width="1.5" stroke-linejoin="round"/>
     <circle cx="9.2" cy="12" r="2.1" fill="#e0f2fe"/></g>"## };
pub static TOOL_SCALE_REF: Icon = Icon { name: "tc-scale_ref", view: 24.0, body: r##"<g fill="none"><path d="M4.5 14L6.2 9.5H17.8L19.5 14V17.5H17.5V16H6.5V17.5H4.5V14Z" fill="#f5c451" fill-opacity=".28" stroke="#f5c451" stroke-width="1.55" stroke-linejoin="round"/>
     <path d="M4.5 5.5H19.5M4.5 4V7M19.5 4V7" stroke="#d4ff3a" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_FLOW_ARROW: Icon = Icon { name: "tc-flow_arrow", view: 24.0, body: r##"<g fill="none"><path d="M4 17.5C6.5 11.5 11 9 19 8.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" stroke-dasharray="3.2 2.2"/>
     <path d="M14.8 5.2L19.8 8.4L15.2 12.2" stroke="#d4ff3a" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_GRANDSTAND: Icon = Icon { name: "tc-grandstand", view: 24.0, body: r##"<g fill="none"><path d="M3.5 18.5H20.5V7.5H15.5V11H11V14.5H3.5V18.5Z" fill="#94a3b8" fill-opacity=".28" stroke="#cbd5e1" stroke-width="1.6" stroke-linejoin="round"/>
     <path d="M14.5 5H20.5V7.5" stroke="#d4ff3a" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_GATE: Icon = Icon { name: "tc-gate", view: 24.0, body: r##"<g fill="none"><path d="M4.5 20V5H19.5V20M4.5 9.5H19.5" stroke="#cbd5e1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="5" width="10" height="4.5" fill="#f5c451" fill-opacity=".3"/>
     <path d="M9 5L11 9.5M13 5L15 9.5" stroke="#f5c451" stroke-width="1.5"/></g>"## };
pub static TOOL_LIGHTTOWER: Icon = Icon { name: "tc-lighttower", view: 24.0, body: r##"<g fill="none"><path d="M12 8.5V20M8.5 20H15.5M9.5 14.5L14.5 12" stroke="#94a3b8" stroke-width="1.7" stroke-linecap="round"/>
     <rect x="6" y="4" width="12" height="4.5" rx="1.2" fill="#fde047" fill-opacity=".35" stroke="#fde047" stroke-width="1.6"/>
     <circle cx="9.2" cy="6.2" r="1" fill="#fff"/><circle cx="14.8" cy="6.2" r="1" fill="#fff"/></g>"## };
pub static TOOL_FUELTANK: Icon = Icon { name: "tc-fueltank", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="7" width="17" height="9" rx="4.2" fill="#ff6b4a" fill-opacity=".28" stroke="#ff7a59" stroke-width="1.65"/>
     <path d="M9.5 7V16M14.5 7V16M7 16V19.5M17 16V19.5" stroke="#ffd84d" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_CONTAINER: Icon = Icon { name: "tc-container", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="6.5" width="17" height="11" rx="1.5" fill="#fb923c" fill-opacity=".26" stroke="#fb923c" stroke-width="1.65"/>
     <path d="M7.5 6.5V17.5M11 6.5V17.5M14.5 6.5V17.5M17.5 6.5V17.5" stroke="#fed7aa" stroke-width="1.2"/></g>"## };
pub static TOOL_CRANE: Icon = Icon { name: "tc-crane", view: 24.0, body: r##"<g fill="none"><path d="M7 20V5H19.5M7 5L14 9.5M4.5 20H10M18 5V12.5" stroke="#f5c451" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M16.5 14C16.5 15.2 18 15.5 18 14.2V12.5" stroke="#cbd5e1" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_HELIPAD: Icon = Icon { name: "tc-helipad", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8.2" fill="#334155" stroke="#f5c451" stroke-width="1.75"/>
     <path d="M8.8 7.8V16.2M15.2 7.8V16.2M8.8 12H15.2" stroke="#ffd84d" stroke-width="2" stroke-linecap="round"/></g>"## };
pub static TOOL_GARAGE: Icon = Icon { name: "tc-garage", view: 24.0, body: r##"<g fill="none"><path d="M3.5 19.5V8.5L12 4L20.5 8.5V19.5H16.5V12H7.5V19.5H3.5Z" fill="#47d98c" fill-opacity=".22" stroke="#47d98c" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M10 15.5H14M12 13.5V17.5" stroke="#d4ff3a" stroke-width="1.6" stroke-linecap="round"/></g>"## };
pub static TOOL_SAFEZONE: Icon = Icon { name: "tc-safezone", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8.2" fill="#38bdf8" fill-opacity=".14" stroke="#38bdf8" stroke-width="1.75" stroke-dasharray="3.5 2"/>
     <circle cx="12" cy="12" r="4.5" stroke="#d4ff3a" stroke-width="1.6"/></g>"## };
pub static TOOL_DEATHZONE: Icon = Icon { name: "tc-deathzone", view: 24.0, body: r##"<g fill="none"><rect x="4" y="4.5" width="16" height="15" rx="2.5" fill="#ff4d6d" fill-opacity=".2" stroke="#ff4d6d" stroke-width="1.7" stroke-dasharray="3 2"/>
     <path d="M9 9L15 15M15 9L9 15" stroke="#ff6b8b" stroke-width="2" stroke-linecap="round"/></g>"## };
pub static TOOL_BLOCKOUT: Icon = Icon { name: "tc-blockout", view: 24.0, body: r##"<g fill="none"><polygon points="12,3.5 20,7.8 20,16.2 12,20.5 4,16.2 4,7.8" fill="#8fb6ff" fill-opacity=".24" stroke="#8fb6ff" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M12 12L20 7.8M12 12V20.5M12 12L4 7.8" stroke="#bae6fd" stroke-width="1.4"/></g>"## };
pub static TOOL_START: Icon = Icon { name: "tc-start", view: 24.0, body: r##"<g fill="none"><path d="M6 4V20M6 5H18V13H6" stroke="#47d98c" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="6" width="3.5" height="3" fill="#47d98c"/><rect x="13.5" y="6" width="3.5" height="3" fill="#47d98c"/><rect x="10.5" y="9" width="3" height="3" fill="#f1f2f4"/></g>"## };
pub static TOOL_FINISH: Icon = Icon { name: "tc-finish", view: 24.0, body: r##"<g fill="none"><path d="M6 4V20M6 5H18V13H6" stroke="#f1f2f4" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="6" width="3.5" height="3" fill="#f1f2f4"/><rect x="13.5" y="6" width="3.5" height="3" fill="#f1f2f4"/><rect x="10.5" y="9" width="3" height="3" fill="#f1f2f4"/></g>"## };
pub static TOOL_SPAWN: Icon = Icon { name: "tc-spawn", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8" fill="#d4ff3a" fill-opacity=".14" stroke="#d4ff3a" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#d4ff3a"/></g>"## };
pub static TOOL_SPRACE: Icon = Icon { name: "tc-sprace", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8" fill="#2fae62" fill-opacity=".14" stroke="#2fae62" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#2fae62"/></g>"## };
pub static TOOL_SPARENA: Icon = Icon { name: "tc-sparena", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8" fill="#e0402f" fill-opacity=".14" stroke="#e0402f" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#e0402f"/></g>"## };
pub static TOOL_SPWORLD: Icon = Icon { name: "tc-spworld", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8" fill="#2f8fe0" fill-opacity=".14" stroke="#2f8fe0" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#2f8fe0"/></g>"## };
pub static TOOL_SPCHAL: Icon = Icon { name: "tc-spchal", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8" fill="#e0a21c" fill-opacity=".14" stroke="#e0a21c" stroke-width="1.7"/>
     <path d="M12 6.8L16.5 15.2L12 13L7.5 15.2L12 6.8Z" fill="#e0a21c"/></g>"## };
pub static TOOL_BOSS: Icon = Icon { name: "tc-boss", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="8.2" fill="#ff4d6d" fill-opacity=".18" stroke="#ff4d6d" stroke-width="1.65"/>
     <path d="M8.5 14.5C8.5 10.5 10 8.5 12 8.5C14 8.5 15.5 10.5 15.5 14.5H8.5Z" fill="#ff4d6d"/>
     <circle cx="10.5" cy="12" r="1" fill="#0d0e10"/><circle cx="13.5" cy="12" r="1" fill="#0d0e10"/>
     <path d="M9.5 16.8H14.5" stroke="#ff8fa3" stroke-width="1.6" stroke-linecap="round"/></g>"## };
pub static TOOL_WEAPON: Icon = Icon { name: "tc-weapon", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="7.5" stroke="#ff6b35" stroke-width="1.6"/>
     <path d="M12 2.8V6M12 18V21.2M2.8 12H6M18 12H21.2" stroke="#ff6b35" stroke-width="1.7" stroke-linecap="round"/>
     <circle cx="12" cy="12" r="2.8" fill="#ffd34d"/></g>"## };
pub static TOOL_HEAL: Icon = Icon { name: "tc-heal", view: 24.0, body: r##"<g fill="none"><rect x="4" y="4" width="16" height="16" rx="4" fill="#47d98c" fill-opacity=".22" stroke="#47d98c" stroke-width="1.7"/>
     <path d="M12 7.5V16.5M7.5 12H16.5" stroke="#f1f2f4" stroke-width="2.6" stroke-linecap="round"/></g>"## };
pub static TOOL_SHIELD: Icon = Icon { name: "tc-shield", view: 24.0, body: r##"<g fill="none"><path d="M12 3.5L19 6.5V11.8C19 16.2 15.9 19.3 12 20.8C8.1 19.3 5 16.2 5 11.8V6.5L12 3.5Z" fill="#38bdf8" fill-opacity=".24" stroke="#38bdf8" stroke-width="1.75" stroke-linejoin="round"/>
     <path d="M12 6.8V17.4" stroke="#bae6fd" stroke-width="1.3" stroke-linecap="round"/></g>"## };
pub static TOOL_PORTAL: Icon = Icon { name: "tc-portal", view: 24.0, body: r##"<g fill="none"><ellipse cx="12" cy="12" rx="7.5" ry="8.5" fill="#c084fc" fill-opacity=".2" stroke="#c084fc" stroke-width="1.75"/>
     <ellipse cx="12" cy="12" rx="4" ry="5" stroke="#38bdf8" stroke-width="1.6"/>
     <circle cx="12" cy="12" r="1.6" fill="#f1f2f4"/></g>"## };
pub static TOOL_RTRAP: Icon = Icon { name: "tc-rtrap", view: 24.0, body: r##"<g fill="none"><polygon points="12,3.2 20.8,19 3.2,19" fill="#f5c451" fill-opacity=".24" stroke="#f5c451" stroke-width="1.7" stroke-linejoin="round"/>
     <path d="M10.2 10.2C10.2 9.1 11 8.4 12 8.4C13 8.4 13.8 9.1 13.8 10.1C13.8 11.2 12 11.6 12 13" stroke="#f1f2f4" stroke-width="1.7" stroke-linecap="round"/>
     <circle cx="12" cy="15.8" r="1.1" fill="#f5c451"/></g>"## };
pub static TOOL_RTRAP_BRUSH: Icon = Icon { name: "tc-rtrap_brush", view: 24.0, body: r##"<g fill="none"><circle cx="10.5" cy="13.5" r="5.8" fill="#ff7d5c" fill-opacity=".2" stroke="#ff7d5c" stroke-width="1.6" stroke-dasharray="2.5 2"/>
     <path d="M16 4.5L17 7.2L19.8 8.2L17 9.2L16 12L15 9.2L12.2 8.2L15 7.2L16 4.5Z" fill="#d4ff3a"/>
     <circle cx="9" cy="13" r="1.3" fill="#ff6b6b"/><circle cx="12.5" cy="15" r="1.3" fill="#f5c451"/></g>"## };
pub static TOOL_SAW: Icon = Icon { name: "tc-saw", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="7.5" fill="#cbd5e1" fill-opacity=".26" stroke="#e2e8f0" stroke-width="1.7" stroke-dasharray="2.6 1.5"/>
     <circle cx="12" cy="12" r="4.2" stroke="#94a3b8" stroke-width="1.4"/>
     <circle cx="12" cy="12" r="2" fill="#ef4444"/></g>"## };
pub static TOOL_LASER: Icon = Icon { name: "tc-laser", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="6" width="3.5" height="12" rx="1" fill="#64748b"/>
     <rect x="17" y="6" width="3.5" height="12" rx="1" fill="#64748b"/>
     <path d="M7 9H17M7 12H17M7 15H17" stroke="#ff3b3b" stroke-width="1.9" stroke-linecap="round"/></g>"## };
pub static TOOL_BALL: Icon = Icon { name: "tc-ball", view: 24.0, body: r##"<g fill="none"><path d="M5 18.5L19 5.5" stroke="#8a6d52" stroke-width="4.5" stroke-linecap="round"/>
     <circle cx="5.5" cy="18" r="3" fill="#8c2f22" stroke="#e0a21c" stroke-width="1.5"/>
     <circle cx="18.5" cy="6" r="3" fill="#4a3560" stroke="#b07ae0" stroke-width="1.5"/>
     <circle cx="12" cy="12" r="2.4" fill="#d9dee2"/></g>"## };
pub static TOOL_TURNL: Icon = Icon { name: "tc-turnl", view: 24.0, body: r##"<g fill="none"><rect x="3" y="6.5" width="18" height="8.5" rx="1.2" fill="#2f2a3d" stroke="#e0b92c" stroke-width="1.4"/>
     <path d="M9 8.5L6.5 10.75L9 13M13.5 8.5L11 10.75L13.5 13M18 8.5L15.5 10.75L18 13" stroke="#ffe23a" stroke-width="1.6" stroke-linejoin="round" fill="none"/>
     <path d="M7.5 15V19.5M16.5 15V19.5" stroke="#e0b92c" stroke-width="1.6"/></g>"## };
pub static TOOL_TURNR: Icon = Icon { name: "tc-turnr", view: 24.0, body: r##"<g fill="none"><rect x="3" y="6.5" width="18" height="8.5" rx="1.2" fill="#2f2a3d" stroke="#e0b92c" stroke-width="1.4"/>
     <path d="M6 8.5L8.5 10.75L6 13M10.5 8.5L13 10.75L10.5 13M15 8.5L17.5 10.75L15 13" stroke="#ffe23a" stroke-width="1.6" stroke-linejoin="round" fill="none"/>
     <path d="M7.5 15V19.5M16.5 15V19.5" stroke="#e0b92c" stroke-width="1.6"/></g>"## };
pub static TOOL_THORNS: Icon = Icon { name: "tc-thorns", view: 24.0, body: r##"<g fill="none"><path d="M4 18.5L7 8.5L10 18.5M9 18.5L12 6.5L15 18.5M14 18.5L17 8.5L20 18.5" fill="#e4c491" fill-opacity=".3" stroke="#e4c491" stroke-width="1.6" stroke-linejoin="round"/></g>"## };
pub static TOOL_CATA: Icon = Icon { name: "tc-cata", view: 24.0, body: r##"<g fill="none"><path d="M4 18H19M7 18V12.5M14 18V12.5M6.5 14L17 6.5" stroke="#c89054" stroke-width="1.8" stroke-linecap="round"/>
     <circle cx="17.5" cy="6.5" r="2.6" fill="#64748b" stroke="#cbd5e1" stroke-width="1.2"/></g>"## };
pub static TOOL_MINE: Icon = Icon { name: "tc-mine", view: 24.0, body: r##"<g fill="none"><circle cx="12" cy="12" r="6" fill="#3f444d" stroke="#9ca3af" stroke-width="1.6"/>
     <path d="M12 3.5V6M12 18V20.5M3.5 12H6M18 12H20.5M6 6L7.8 7.8M16.2 16.2L18 18M18 6L16.2 7.8M7.8 16.2L6 18" stroke="#cbd5e1" stroke-width="1.5" stroke-linecap="round"/>
     <circle cx="12" cy="12" r="2.4" fill="#ff3b3b"/></g>"## };
pub static TOOL_FLAME: Icon = Icon { name: "tc-flame", view: 24.0, body: r##"<g fill="none"><path d="M12 3.5C15.5 7.5 18 10.6 18 14.2C18 17.5 15.3 20 12 20C8.7 20 6 17.5 6 14.2C6 11.4 7.7 9 9.5 7.2C9.5 9.2 10.6 10.2 11.5 10.5C11 8 11.3 5.8 12 3.5Z" fill="#ff7a29" fill-opacity=".35" stroke="#ff7a29" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M12 12.2C13.6 14 14.2 15.2 14.2 16.5C14.2 17.8 13.2 18.8 12 18.8C10.8 18.8 9.8 17.8 9.8 16.5C9.8 15.2 10.6 13.8 12 12.2Z" fill="#ffd34d"/></g>"## };
pub static TOOL_CRUSHER: Icon = Icon { name: "tc-crusher", view: 24.0, body: r##"<g fill="none"><path d="M4.5 19.5V5.5H19.5V19.5" stroke="#94a3b8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
     <rect x="7" y="8" width="10" height="5.5" rx="1" fill="#f5c451" fill-opacity=".32" stroke="#f5c451" stroke-width="1.5"/>
     <path d="M8.5 13.5L9.5 15.8L10.5 13.5M11.2 13.5L12 15.8L12.8 13.5M13.5 13.5L14.5 15.8L15.5 13.5" stroke="#ff6b6b" stroke-width="1.4" stroke-linejoin="round"/></g>"## };
pub static TOOL_HAZARD: Icon = Icon { name: "tc-hazard", view: 24.0, body: r##"<g fill="none"><ellipse cx="12" cy="14.5" rx="8.5" ry="5" fill="#84cc16" fill-opacity=".28" stroke="#a3e635" stroke-width="1.65"/>
     <circle cx="9" cy="13.5" r="1.4" fill="#d4ff3a"/><circle cx="14.5" cy="15" r="1.1" fill="#d4ff3a"/>
     <path d="M9.5 8.5C9.5 7 10.5 6.5 10.5 5M14 9.5C14 8 15 7.5 15 6" stroke="#a3e635" stroke-width="1.5" stroke-linecap="round"/></g>"## };
pub static TOOL_EASTER: Icon = Icon { name: "tc-easter", view: 24.0, body: r##"<g fill="none"><path d="M12 3.5C15.5 3.5 18 9.2 18 14C18 17.8 15.4 20.5 12 20.5C8.6 20.5 6 17.8 6 14C6 9.2 8.5 3.5 12 3.5Z" fill="#ffd84d" fill-opacity=".32" stroke="#ffd84d" stroke-width="1.75"/>
     <path d="M6.8 12.2L9.5 14L12 12L14.5 14L17.2 12.2" stroke="#fff3a8" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
     <circle cx="18.8" cy="5.5" r="1.4" fill="#d4ff3a"/></g>"## };
pub static TOOL_SECRETWALL: Icon = Icon { name: "tc-secretwall", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="5.5" width="17" height="13" rx="1.5" fill="#7c7388" fill-opacity=".3" stroke="#b9bbc2" stroke-width="1.5"/>
     <path d="M12.5 5.5L10.5 10L14 12.8L11.5 18.5" stroke="#ffd84d" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
     <path d="M10.5 10L7.5 11.2M14 12.8L17 11.8" stroke="#ffd84d" stroke-width="1.4" stroke-linecap="round"/></g>"## };
pub static TOOL_SWITCH: Icon = Icon { name: "tc-switch", view: 24.0, body: r##"<g fill="none"><rect x="4" y="15" width="16" height="4.5" rx="1.2" fill="#334155" stroke="#94a3b8" stroke-width="1.4"/>
     <path d="M12 15L16.5 6.5" stroke="#d4ff3a" stroke-width="2.2" stroke-linecap="round"/>
     <circle cx="17" cy="6" r="2.3" fill="#d4ff3a"/></g>"## };
pub static TOOL_BLUE: Icon = Icon { name: "tc-blue", view: 24.0, body: r##"<g fill="none"><path d="M9.5 4.5H14.5V7.5L17 11V18.5C17 19.3 16.3 20 15.5 20H8.5C7.7 20 7 19.3 7 18.5V11L9.5 7.5V4.5Z" fill="#38bdf8" fill-opacity=".32" stroke="#58c4ff" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M9 4.5H15" stroke="#bae6fd" stroke-width="1.8" stroke-linecap="round"/></g>"## };
pub static TOOL_ORANGE: Icon = Icon { name: "tc-orange", view: 24.0, body: r##"<g fill="none"><path d="M9.5 4.5H14.5V7.5L17 11V18.5C17 19.3 16.3 20 15.5 20H8.5C7.7 20 7 19.3 7 18.5V11L9.5 7.5V4.5Z" fill="#fb923c" fill-opacity=".32" stroke="#ffa23d" stroke-width="1.65" stroke-linejoin="round"/>
     <path d="M9 4.5H15" stroke="#fed7aa" stroke-width="1.8" stroke-linecap="round"/></g>"## };
pub static TOOL_BOX: Icon = Icon { name: "tc-box", view: 24.0, body: r##"<g fill="none"><rect x="4.5" y="4.5" width="15" height="15" rx="3" fill="#a855f7" fill-opacity=".3" stroke="#c084fc" stroke-width="1.7"/>
     <path d="M9.8 9.6C9.8 8.3 10.8 7.5 12 7.5C13.3 7.5 14.2 8.3 14.2 9.5C14.2 10.8 12 11.3 12 13" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round"/>
     <circle cx="12" cy="16" r="1.1" fill="#ffffff"/></g>"## };
pub static TOOL_TURBO: Icon = Icon { name: "tc-turbo", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="6" width="17" height="12" rx="2.5" fill="#10383d" stroke="#39f0d8" stroke-width="1.5"/>
     <path d="M7 9L10.2 12L7 15M11.2 9L14.4 12L11.2 15M15.4 9L18.6 12L15.4 15" stroke="#39f0d8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></g>"## };
pub static TOOL_GROUP: Icon = Icon { name: "tc-group", view: 24.0, body: r##"<g fill="none"><rect x="3.5" y="4.5" width="17" height="15" rx="2.5" fill="#38bdf8" fill-opacity=".14" stroke="#38bdf8" stroke-width="1.6" stroke-dasharray="3.5 2"/>
     <rect x="7" y="8" width="4.5" height="4.5" rx="1" fill="#d4ff3a"/>
     <rect x="13" y="12" width="4.5" height="4.5" rx="1" fill="#7dd3fc"/>
     <path d="M9.2 12.5V14.2H13" stroke="#e0f2fe" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></g>"## };

pub fn tool_icon(id: &str) -> &'static Icon {
    match id {
        "sel" => &TOOL_SEL,
        "erase" => &TOOL_ERASE,
        "rule" => &TOOL_RULE,
        "note" => &TOOL_NOTE,
        "pen" => &TOOL_PEN,
        "arena" => &TOOL_ARENA,
        "wall" => &TOOL_WALL,
        "field" => &TOOL_FIELD,
        "verge" => &TOOL_VERGE,
        "ang" => &TOOL_ANG,
        "arc" => &TOOL_ARC,
        "plr" => &TOOL_PLR,
        "plo" => &TOOL_PLO,
        "fence" => &TOOL_FENCE,
        "ring" => &TOOL_RING,
        "join" => &TOOL_JOIN,
        "wid" => &TOOL_WID,
        "block" => &TOOL_BLOCK,
        "up" => &TOOL_UP,
        "down" => &TOOL_DOWN,
        "gap" => &TOOL_GAP,
        "drop" => &TOOL_DROP,
        "dip" => &TOOL_DIP,
        "hump" => &TOOL_HUMP,
        "kick" => &TOOL_KICK,
        "tl" => &TOOL_TL,
        "tr" => &TOOL_TR,
        "jpad" => &TOOL_JPAD,
        "brw" => &TOOL_BRW,
        "brl" => &TOOL_BRL,
        "brs" => &TOOL_BRS,
        "tun" => &TOOL_TUN,
        "mount" => &TOOL_MOUNT,
        "rock" => &TOOL_ROCK,
        "bldg" => &TOOL_BLDG,
        "bunker" => &TOOL_BUNKER,
        "pine" => &TOOL_PINE,
        "river" => &TOOL_RIVER,
        "pool" => &TOOL_POOL,
        "rock_brush" => &TOOL_ROCK_BRUSH,
        "wfall" => &TOOL_WFALL,
        "waterfall" => &TOOL_WATERFALL,
        "wet" => &TOOL_WET,
        "ice" => &TOOL_ICE,
        "cave" => &TOOL_CAVE,
        "mineshaft" => &TOOL_MINESHAFT,
        "rail" => &TOOL_RAIL,
        "train" => &TOOL_TRAIN,
        "vfx_rain" => &TOOL_VFX_RAIN,
        "vfx_snow" => &TOOL_VFX_SNOW,
        "vfx_lightning" => &TOOL_VFX_LIGHTNING,
        "vfx_storm" => &TOOL_VFX_STORM,
        "vfx_tornado" => &TOOL_VFX_TORNADO,
        "zone" => &TOOL_ZONE,
        "prompt_pin" => &TOOL_PROMPT_PIN,
        "cam_pin" => &TOOL_CAM_PIN,
        "scale_ref" => &TOOL_SCALE_REF,
        "flow_arrow" => &TOOL_FLOW_ARROW,
        "grandstand" => &TOOL_GRANDSTAND,
        "gate" => &TOOL_GATE,
        "lighttower" => &TOOL_LIGHTTOWER,
        "fueltank" => &TOOL_FUELTANK,
        "container" => &TOOL_CONTAINER,
        "crane" => &TOOL_CRANE,
        "helipad" => &TOOL_HELIPAD,
        "garage" => &TOOL_GARAGE,
        "safezone" => &TOOL_SAFEZONE,
        "deathzone" => &TOOL_DEATHZONE,
        "blockout" => &TOOL_BLOCKOUT,
        "start" => &TOOL_START,
        "finish" => &TOOL_FINISH,
        "spawn" => &TOOL_SPAWN,
        "sprace" => &TOOL_SPRACE,
        "sparena" => &TOOL_SPARENA,
        "spworld" => &TOOL_SPWORLD,
        "spchal" => &TOOL_SPCHAL,
        "boss" => &TOOL_BOSS,
        "weapon" => &TOOL_WEAPON,
        "heal" => &TOOL_HEAL,
        "shield" => &TOOL_SHIELD,
        "portal" => &TOOL_PORTAL,
        "rtrap" => &TOOL_RTRAP,
        "rtrap_brush" => &TOOL_RTRAP_BRUSH,
        "saw" => &TOOL_SAW,
        "laser" => &TOOL_LASER,
        "ball" => &TOOL_BALL,
        "turnl" => &TOOL_TURNL,
        "turnr" => &TOOL_TURNR,
        "thorns" => &TOOL_THORNS,
        "cata" => &TOOL_CATA,
        "mine" => &TOOL_MINE,
        "flame" => &TOOL_FLAME,
        "crusher" => &TOOL_CRUSHER,
        "hazard" => &TOOL_HAZARD,
        "easter" => &TOOL_EASTER,
        "secretwall" => &TOOL_SECRETWALL,
        "switch" => &TOOL_SWITCH,
        "blue" => &TOOL_BLUE,
        "orange" => &TOOL_ORANGE,
        "box" => &TOOL_BOX,
        "turbo" => &TOOL_TURBO,
        "group" => &TOOL_GROUP,
        _ => &TOOL_SEL,
    }
}
