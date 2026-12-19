/**
 * ToolShelf v3.1 Custom Offline SVG Icon System
 * Dual Icon Theme:
 *   - "precision" (Default · Plan C): Razor-sharp 1.5px optical geometry + micro-accent nodes (Raycast / Vercel style)
 *   - "squircle"  (Plan A): Apple SF-style gradient super-ellipse badges with crisp white inner glyphs (macOS style)
 *
 * 100% Pure Offline Inline SVG — Zero CDN / Zero External Fonts / Zero Remote Assets
 */

export type IconStyleMode = "precision" | "squircle";

let activeIconStyle: IconStyleMode = "precision";

export function setIconStyle(style?: string | null): void {
  activeIconStyle = style === "squircle" ? "squircle" : "precision";
}

export function getIconStyle(): IconStyleMode {
  return activeIconStyle;
}

export type GlyphKey =
  // Navigation
  | "home"
  | "tools"
  | "atlas"
  | "workflows"
  | "studio"
  | "search"
  | "dna"
  | "plugins"
  // Focus modes & Island
  | "focus_all"
  | "office"
  | "gaming"
  | "dev"
  | "island"
  // File kinds
  | "file_image"
  | "file_pdf"
  | "file_archive"
  | "file_exe"
  | "file_text"
  | "file_folder"
  | "file_other"
  // Builtin Studio modules
  | "bt_cmd_shelf"
  | "bt_site_vault"
  | "bt_glossary"
  | "bt_crypto_lock"
  | "bt_pdf"
  | "bt_image"
  | "bt_file_tidy"
  | "bt_diff"
  | "bt_qr_rmb"
  | "bt_save_shelf"
  | "bt_path_guard"
  // Utility UI actions
  | "copy"
  | "move"
  | "zip"
  | "lock"
  | "unlock"
  | "pin"
  | "key"
  | "shield"
  | "upload"
  | "download"
  | "palette"
  | "dice"
  | "rocket"
  | "diff"
  | "poster"
  | "check";

interface GlyphSpec {
  grad: [string, string];
  line: string;
  solid: string;
}

const GLYPHS: Record<GlyphKey, GlyphSpec> = {
  // ==================== Navigation ====================
  home: {
    grad: ["#0A84FF", "#38BDF8"],
    line: `<path d="M3.8 10.6 11.1 4.4a1.4 1.4 0 0 1 1.8 0l7.3 6.2"/><path d="M6 9.2v8.8a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V9.2"/><path d="M9.8 20v-4.8a1.2 1.2 0 0 1 1.2-1.2h2a1.2 1.2 0 0 1 1.2 1.2V20"/>`,
    solid: `<path d="M12 3.2 4.1 9.6a1.4 1.4 0 0 0-.5 1.1v8.1A2.2 2.2 0 0 0 5.8 21h3.7v-5.3a1.5 1.5 0 0 1 1.5-1.5h2a1.5 1.5 0 0 1 1.5 1.5V21h3.7a2.2 2.2 0 0 0 2.2-2.2v-8.1c0-.4-.2-.8-.5-1.1L12 3.2Z"/>`,
  },
  tools: {
    grad: ["#5856D6", "#8B5CF6"],
    line: `<path d="M12 3 4.2 7.3v9.4L12 21l7.8-4.3V7.3L12 3Z"/><path d="M4.2 7.3 12 11.6l7.8-4.3"/><path d="M12 11.6V21"/>`,
    solid: `<path d="M12 2.6 4.2 6.8l7.8 4.2 7.8-4.2L12 2.6Z"/><path d="M3.5 8.6v7.1c0 .7.4 1.4 1 1.8l6.7 3.8v-8.5L3.5 8.6Z" opacity=".78"/><path d="M20.5 8.6v7.1c0 .7-.4 1.4-1 1.8l-6.7 3.8v-8.5l7.7-4.2Z" opacity=".95"/>`,
  },
  atlas: {
    grad: ["#0EA5E9", "#14B8A6"],
    line: `<rect x="3.5" y="3.5" width="7.2" height="7.2" rx="1.8"/><rect x="13.3" y="3.5" width="7.2" height="7.2" rx="1.8" opacity=".75"/><rect x="3.5" y="13.3" width="7.2" height="7.2" rx="1.8" opacity=".75"/><rect x="13.3" y="13.3" width="7.2" height="7.2" rx="1.8"/><circle cx="16.9" cy="7.1" r="1.2" fill="currentColor" stroke="none"/>`,
    solid: `<rect x="3.5" y="3.5" width="7.4" height="7.4" rx="2"/><rect x="13.1" y="3.5" width="7.4" height="7.4" rx="2" opacity=".68"/><rect x="3.5" y="13.1" width="7.4" height="7.4" rx="2" opacity=".68"/><rect x="13.1" y="13.1" width="7.4" height="7.4" rx="2"/>`,
  },
  workflows: {
    grad: ["#F59E0B", "#F97316"],
    line: `<path d="M13.2 2.8 5.2 13.2h6.2l-1 8 8.4-10.8h-6.4l.8-7.6Z"/>`,
    solid: `<path d="M13.5 2.5 5.2 13.1c-.4.5 0 1.2.6 1.2h5.1l-.8 6.9c-.1.7.8 1.1 1.3.5l7.5-10.3c.4-.5 0-1.3-.6-1.3h-4.9l.9-7c.1-.7-.4-1.1-.8-.6Z"/>`,
  },
  studio: {
    grad: ["#EC4899", "#F43F5E"],
    line: `<rect x="3.2" y="8" width="17.6" height="12" rx="2.4"/><path d="M8.5 8V6.2A2.2 2.2 0 0 1 10.7 4h2.6a2.2 2.2 0 0 1 2.2 2.2V8"/><path d="M3.2 13.2h17.6"/><rect x="10" y="11.6" width="4" height="3.2" rx=".7"/>`,
    solid: `<path d="M9 4.5h6a2 2 0 0 1 2 2v1.5h2.5A1.5 1.5 0 0 1 21 9.5V13H3V9.5A1.5 1.5 0 0 1 4.5 8H7V6.5a2 2 0 0 1 2-2Z"/><path d="M3 14.5h6.6v1a1.4 1.4 0 0 0 1.4 1.4h2a1.4 1.4 0 0 0 1.4-1.4v-1H21v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4Z" opacity=".82"/>`,
  },
  search: {
    grad: ["#06B6D4", "#3B82F6"],
    line: `<circle cx="10.8" cy="10.8" r="6.8"/><path d="m15.9 15.9 4.3 4.3"/><path d="M8.2 9.4a3.2 3.2 0 0 1 2.9-1.7" opacity=".55"/>`,
    solid: `<circle cx="10.8" cy="10.8" r="6.6" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="m15.8 15.8 4.4 4.4" stroke="currentColor" stroke-width="2.6"/><circle cx="10.8" cy="10.8" r="3" opacity=".3"/>`,
  },
  dna: {
    grad: ["#10B981", "#059669"],
    line: `<rect x="4" y="7" width="16" height="13.2" rx="2.4"/><path d="M9 7V5.2A1.8 1.8 0 0 1 10.8 3.4h2.4A1.8 1.8 0 0 1 15 5.2V7"/><path d="M8.6 7v13.2M15.4 7v13.2" opacity=".7"/>`,
    solid: `<rect x="4" y="6.8" width="16" height="13.5" rx="3"/><path d="M9 6.8V5a1.8 1.8 0 0 1 1.8-1.8h2.4A1.8 1.8 0 0 1 15 5v1.8" fill="none" stroke="currentColor" stroke-width="2"/><rect x="8.2" y="6.8" width="1.8" height="13.5" fill="rgba(0,0,0,.18)"/><rect x="14" y="6.8" width="1.8" height="13.5" fill="rgba(0,0,0,.18)"/>`,
  },
  plugins: {
    grad: ["#8B5CF6", "#6366F1"],
    line: `<path d="M14.7 4.2a2.2 2.2 0 1 0-4.4 0v1H6.2A1.2 1.2 0 0 0 5 6.4v4.1h1a2.2 2.2 0 1 1 0 4.4H5v3.9a1.2 1.2 0 0 0 1.2 1.2h4v-1a2.2 2.2 0 1 1 4.4 0v1h4a1.2 1.2 0 0 0 1.2-1.2v-4h-1a2.2 2.2 0 1 1 0-4.4h1V6.4a1.2 1.2 0 0 0-1.2-1.2h-4.1v-1Z"/>`,
    solid: `<path d="M14.7 4.2a2.2 2.2 0 1 0-4.4 0v1H6.2A1.2 1.2 0 0 0 5 6.4v4.1h1a2.2 2.2 0 1 1 0 4.4H5v3.9a1.2 1.2 0 0 0 1.2 1.2h4v-1a2.2 2.2 0 1 1 4.4 0v1h4a1.2 1.2 0 0 0 1.2-1.2v-4h-1a2.2 2.2 0 1 1 0-4.4h1V6.4a1.2 1.2 0 0 0-1.2-1.2h-4.1v-1Z"/>`,
  },

  // ==================== Focus Modes & Dynamic Island ====================
  focus_all: {
    grad: ["#6366F1", "#06B6D4"],
    line: `<path d="M12 3.2 14.1 9.1 20 11.2 14.1 13.3 12 19.2 9.9 13.3 4 11.2 9.9 9.1 12 3.2Z"/><circle cx="18.6" cy="5.8" r="1.2" fill="currentColor" stroke="none"/>`,
    solid: `<path d="M12 2.8 14.1 9l6.2 2.1-6.2 2.1L12 19.4 9.9 13.2 3.7 11.1 9.9 9 12 2.8Z"/><path d="m18.6 15.2.9 2.3 2.3.9-2.3.9-.9 2.3-.9-2.3-2.3-.9 2.3-.9.9-2.3Z" opacity=".75"/>`,
  },
  office: {
    grad: ["#3B82F6", "#1D4ED8"],
    line: `<rect x="3" y="7.5" width="18" height="12.2" rx="2.2"/><path d="M9 7.5V5.6A1.6 1.6 0 0 1 10.6 4h2.8A1.6 1.6 0 0 1 15 5.6v1.9"/><path d="M3 12.4c3.2 1.7 14.8 1.7 18 0"/>`,
    solid: `<rect x="3" y="7.4" width="18" height="12.6" rx="2.4"/><path d="M9 7.4V5.6A1.6 1.6 0 0 1 10.6 4h2.8A1.6 1.6 0 0 1 15 5.6v1.8" fill="none" stroke="currentColor" stroke-width="2"/><path d="M3 12.2h18" stroke="rgba(0,0,0,.22)" stroke-width="1.5"/>`,
  },
  gaming: {
    grad: ["#8B5CF6", "#D946EF"],
    line: `<path d="M6.6 7.6h10.8a4.1 4.1 0 0 1 4 4.9l-.7 3.4a2.7 2.7 0 0 1-4.6 1.2l-1.8-1.7H9.7l-1.8 1.7a2.7 2.7 0 0 1-4.6-1.2l-.7-3.4a4.1 4.1 0 0 1 4-4.9Z"/><path d="M7.8 10v3.8M5.9 11.9h3.8"/><circle cx="15.6" cy="11" r="1" fill="currentColor" stroke="none"/><circle cx="17.6" cy="12.9" r="1" fill="currentColor" stroke="none"/>`,
    solid: `<path d="M6.6 7.5h10.8a4.2 4.2 0 0 1 4.1 5l-.8 3.6a2.8 2.8 0 0 1-4.8 1.3L14.2 15.6H9.8l-1.7 1.8a2.8 2.8 0 0 1-4.8-1.3l-.8-3.6a4.2 4.2 0 0 1 4.1-5Z"/><circle cx="15.6" cy="11.2" r="1.2" fill="rgba(0,0,0,.28)"/><circle cx="17.8" cy="13" r="1.2" fill="rgba(0,0,0,.28)"/>`,
  },
  dev: {
    grad: ["#334155", "#0F172A"],
    line: `<rect x="3" y="4.6" width="18" height="14.8" rx="2.5"/><path d="m7.6 9.6 3 2.5-3 2.5"/><path d="M12.8 14.6h3.8"/>`,
    solid: `<rect x="3" y="4.5" width="18" height="15" rx="3"/><path d="m7.8 9.6 3 2.4-3 2.4M12.6 14.5h3.8" fill="none" stroke="rgba(255,255,255,.95)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  island: {
    grad: ["#1F2937", "#0F172A"],
    line: `<rect x="2.6" y="7" width="18.8" height="10" rx="5"/><circle cx="7.6" cy="12" r="2" fill="#34C759" stroke="none"/><path d="M12 12h5.2"/>`,
    solid: `<rect x="2.6" y="7" width="18.8" height="10" rx="5"/><circle cx="7.6" cy="12" r="2.2" fill="#34C759"/><rect x="11.8" y="10.8" width="6" height="2.4" rx="1.2" opacity=".7"/>`,
  },

  // ==================== File Kinds ====================
  file_image: {
    grad: ["#EC4899", "#A855F7"],
    line: `<rect x="3" y="4.2" width="18" height="15.6" rx="2.4"/><circle cx="8.5" cy="9.2" r="1.5" fill="currentColor" stroke="none"/><path d="m4.2 17.6 5.1-4.8 3.8 3.5 3.1-2.8 3.6 4.1"/>`,
    solid: `<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="8.6" cy="9.2" r="1.8" fill="rgba(0,0,0,.22)"/><path d="m3.6 17 5.2-5 4.2 3.8 3.2-3 4.2 4.2H3.6Z" opacity=".68"/>`,
  },
  file_pdf: {
    grad: ["#EF4444", "#DC2626"],
    line: `<path d="M13.6 3H6.4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h11.2a2 2 0 0 0 2-2V9L13.6 3Z"/><path d="M13.6 3v5.4a.6.6 0 0 0 .6.6h5.4"/><path d="M8.4 13.4h7.2M8.4 16.8h4.6"/>`,
    solid: `<path d="M6.2 3h7.6l5 5v11.5a2 2 0 0 1-2 2H6.2a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z"/><path d="M8 13.4h8M8 17h5" stroke="rgba(0,0,0,.24)" stroke-width="1.9" stroke-linecap="round"/>`,
  },
  file_archive: {
    grad: ["#F59E0B", "#D97706"],
    line: `<rect x="4" y="3.5" width="16" height="17" rx="2.2"/><path d="M12 3.5v2m0 2v2m0 2v2"/><rect x="10" y="13.5" width="4" height="4.2" rx=".8"/>`,
    solid: `<rect x="4" y="3.5" width="16" height="17" rx="2.5"/><path d="M12 3.5v8" stroke="rgba(0,0,0,.24)" stroke-width="2" stroke-dasharray="2 2"/><rect x="9.5" y="12.5" width="5" height="5" rx="1" fill="rgba(0,0,0,.24)"/>`,
  },
  file_exe: {
    grad: ["#475569", "#1E293B"],
    line: `<rect x="4" y="4" width="16" height="16" rx="2.6"/><path d="m8.8 9.2 3 2.8-3 2.8M13.2 14.8h2.6"/>`,
    solid: `<rect x="4" y="4" width="16" height="16" rx="3"/><path d="m8.8 9.2 3 2.8-3 2.8M13.2 14.8h2.6" fill="none" stroke="rgba(255,255,255,.95)" stroke-width="2" stroke-linecap="round"/>`,
  },
  file_text: {
    grad: ["#3B82F6", "#2563EB"],
    line: `<path d="M14 3H6.4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h11.2a2 2 0 0 0 2-2V8.4L14 3Z"/><path d="M8.5 11.5h7M8.5 15h5M8.5 8h2.5"/>`,
    solid: `<path d="M6.2 3h7.6l5 5v11.5a2 2 0 0 1-2 2H6.2a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z"/><path d="M8.5 12h7M8.5 15.6h4.5" stroke="rgba(0,0,0,.22)" stroke-width="1.9" stroke-linecap="round"/>`,
  },
  file_folder: {
    grad: ["#0EA5E9", "#0284C7"],
    line: `<path d="M3.2 6.8a2 2 0 0 1 2-2h4l2 2.2h7.6a2 2 0 0 1 2 2v8.6a2 2 0 0 1-2 2H5.2a2 2 0 0 1-2-2V6.8Z"/>`,
    solid: `<path d="M3.2 6.8a2 2 0 0 1 2-2h4.2l2 2.2h7.4a2 2 0 0 1 2 2v8.8a2.2 2.2 0 0 1-2.2 2.2H5.4a2.2 2.2 0 0 1-2.2-2.2V6.8Z"/>`,
  },
  file_other: {
    grad: ["#64748B", "#475569"],
    line: `<path d="M14 3H6.4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h11.2a2 2 0 0 0 2-2V8.4L14 3Z"/><path d="M14 3v5.4h5.6"/>`,
    solid: `<path d="M6.2 3h7.6l5 5v11.5a2 2 0 0 1-2 2H6.2a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z"/>`,
  },

  // ==================== Built-in Studio Modules ====================
  bt_cmd_shelf: {
    grad: ["#2563EB", "#4F46E5"],
    line: `<rect x="3.2" y="4.2" width="17.6" height="15.6" rx="2.4"/><path d="m7.5 9.4 3.2 2.6-3.2 2.6M12.8 14.6h3.8"/>`,
    solid: `<rect x="3" y="4" width="18" height="16" rx="3"/><path d="m7.5 9.5 3 2.5-3 2.5M12.5 14.5h4" fill="none" stroke="rgba(255,255,255,.95)" stroke-width="2" stroke-linecap="round"/>`,
  },
  bt_site_vault: {
    grad: ["#0EA5E9", "#2563EB"],
    line: `<rect x="4.4" y="10.2" width="15.2" height="10.4" rx="2.6"/><path d="M8.4 10.2V7.4a3.6 3.6 0 0 1 7.2 0v2.8"/><circle cx="12" cy="15.4" r="1.4" fill="currentColor" stroke="none"/>`,
    solid: `<path d="M8.5 10V7.5a3.5 3.5 0 0 1 7 0V10" fill="none" stroke="currentColor" stroke-width="2.2"/><rect x="4.5" y="10" width="15" height="10.8" rx="3"/><circle cx="12" cy="15.4" r="1.7" fill="rgba(0,0,0,.24)"/>`,
  },
  bt_glossary: {
    grad: ["#F97316", "#EF4444"],
    line: `<path d="M5 18.8V5.2A2.2 2.2 0 0 1 7.2 3H19v13.8H7.2A2.2 2.2 0 0 0 5 19Z"/><path d="M5 18.8A2.2 2.2 0 0 0 7.2 21H19v-4.2"/><path d="M9.2 8.2h6.2M9.2 11.8h4.2"/>`,
    solid: `<path d="M5.5 3.5H18a1.5 1.5 0 0 1 1.5 1.5v11.5H6.8a2.3 2.3 0 0 0-2.3 2.3V5.5a2 2 0 0 1 1-2Z"/><path d="M4.5 18.8A2.3 2.3 0 0 1 6.8 16.5H19.5V20.5H6.8a2.3 2.3 0 0 1-2.3-1.7Z" opacity=".68"/>`,
  },
  bt_crypto_lock: {
    grad: ["#10B981", "#0D9488"],
    line: `<path d="M12 3 4.4 6v5.7c0 4.8 3.2 8.3 7.6 9.6 4.4-1.3 7.6-4.8 7.6-9.6V6L12 3Z"/><path d="m8.8 12.2 2.2 2.2 4.4-4.6"/>`,
    solid: `<path d="M12 2.6 4.2 5.8v5.9c0 5.1 3.3 8.9 7.8 10.3 4.5-1.4 7.8-5.2 7.8-10.3V5.8L12 2.6Z"/><path d="m9 12.2 2.1 2.1 4.1-4.3" fill="none" stroke="rgba(0,0,0,.24)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  bt_pdf: {
    grad: ["#EF4444", "#DC2626"],
    line: `<path d="M13.6 3H6.4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h11.2a2 2 0 0 0 2-2V9L13.6 3Z"/><path d="M13.6 3v5.4a.6.6 0 0 0 .6.6h5.4"/><path d="M8.4 13.4h7.2M8.4 16.8h4.6"/>`,
    solid: `<path d="M6.2 3h7.6l5 5v11.5a2 2 0 0 1-2 2H6.2a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z"/><path d="M8 13.4h8M8 17h5" stroke="rgba(0,0,0,.24)" stroke-width="1.9" stroke-linecap="round"/>`,
  },
  bt_image: {
    grad: ["#EC4899", "#A855F7"],
    line: `<rect x="3" y="4.2" width="18" height="15.6" rx="2.4"/><circle cx="8.5" cy="9.2" r="1.5" fill="currentColor" stroke="none"/><path d="m4.2 17.6 5.1-4.8 3.8 3.5 3.1-2.8 3.6 4.1"/>`,
    solid: `<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="8.6" cy="9.2" r="1.8" fill="rgba(0,0,0,.22)"/><path d="m3.6 17 5.2-5 4.2 3.8 3.2-3 4.2 4.2H3.6Z" opacity=".68"/>`,
  },
  bt_file_tidy: {
    grad: ["#F59E0B", "#EAB308"],
    line: `<path d="M3.2 6.8a2 2 0 0 1 2-2h4l2 2.2h7.6a2 2 0 0 1 2 2v8.6a2 2 0 0 1-2 2H5.2a2 2 0 0 1-2-2V6.8Z"/><path d="m9.2 13.4 2 2 4-4"/>`,
    solid: `<path d="M3.2 6.8a2 2 0 0 1 2-2h4.2l2 2.2h7.4a2 2 0 0 1 2 2v8.8a2.2 2.2 0 0 1-2.2 2.2H5.4a2.2 2.2 0 0 1-2.2-2.2V6.8Z"/><path d="m9 13.6 2 2 4.2-4.2" fill="none" stroke="rgba(0,0,0,.24)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  bt_diff: {
    grad: ["#6366F1", "#3B82F6"],
    line: `<rect x="3.2" y="4.2" width="7.5" height="15.6" rx="2"/><rect x="13.3" y="4.2" width="7.5" height="15.6" rx="2"/><path d="M5.4 9h3.1M5.4 12.5h3.1M15.5 9h3.1M15.5 12.5h2"/>`,
    solid: `<rect x="3" y="4" width="7.8" height="16" rx="2"/><rect x="13.2" y="4" width="7.8" height="16" rx="2" opacity=".72"/>`,
  },
  bt_qr_rmb: {
    grad: ["#14B8A6", "#06B6D4"],
    line: `<rect x="3.6" y="3.6" width="6.8" height="6.8" rx="1.4"/><rect x="13.6" y="3.6" width="6.8" height="6.8" rx="1.4"/><rect x="3.6" y="13.6" width="6.8" height="6.8" rx="1.4"/><path d="M13.6 13.6h3v3h-3zM17.4 17.4h3v3h-3zM17.4 13.6h3M13.6 17.4v3"/>`,
    solid: `<rect x="3.5" y="3.5" width="7" height="7" rx="1.6"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.6"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.6"/><rect x="13.5" y="13.5" width="3.2" height="3.2" rx=".8"/><rect x="17.3" y="17.3" width="3.2" height="3.2" rx=".8"/>`,
  },
  bt_save_shelf: {
    grad: ["#8B5CF6", "#6366F1"],
    line: `<path d="M5.5 3.6h10.6L20 7.5v11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V5.6a2 2 0 0 1 1.5-2Z"/><path d="M7.8 20.4v-6a1 1 0 0 1 1-1h6.4a1 1 0 0 1 1 1v6"/><path d="M8 3.6v4.2h6.8"/>`,
    solid: `<path d="M5 3.5h10.8L20 7.7V18.5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-13a2 2 0 0 1 1-2Z"/><rect x="7.5" y="13" width="9" height="7.5" rx="1.2" fill="rgba(0,0,0,.22)"/>`,
  },
  bt_path_guard: {
    grad: ["#06B6D4", "#0284C7"],
    line: `<circle cx="12" cy="12" r="8.8" opacity=".45"/><path d="M3.2 12h4l2.4-5.4 3.4 10.8 2.6-7.2 1.6 1.8h3.6"/>`,
    solid: `<path d="M2 12.2h4.2l2.6-6.2 3.8 12.4 2.8-8.2 1.8 2h4.8" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>`,
  },

  // ==================== Utility UI Actions ====================
  copy: {
    grad: ["#3B82F6", "#2563EB"],
    line: `<rect x="9" y="9" width="11.5" height="11.5" rx="2"/><path d="M5 15H4a1.8 1.8 0 0 1-1.8-1.8V4.8A1.8 1.8 0 0 1 4 3h8.4a1.8 1.8 0 0 1 1.8 1.8v1"/>`,
    solid: `<rect x="9" y="9" width="11.5" height="11.5" rx="2.4"/><path d="M5 15H4a2 2 0 0 1-2-2V4.5A2 2 0 0 1 4 2.5h8.5a2 2 0 0 1 2 2V6" opacity=".55"/>`,
  },
  move: {
    grad: ["#6366F1", "#4F46E5"],
    line: `<path d="M4 12h15"/><path d="m13 6 6 6-6 6"/>`,
    solid: `<path d="M4 12h15M13 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  zip: {
    grad: ["#F59E0B", "#EA580C"],
    line: `<path d="M12 3 4.2 7.2v9.6L12 21l7.8-4.2V7.2L12 3Z"/><path d="M4.2 7.2 12 11.4l7.8-4.2M12 11.4V21"/>`,
    solid: `<path d="M12 2.8 4.2 7l7.8 4.2 7.8-4.2L12 2.8Z"/><path d="M3.5 8.8v6.8l8.5 4.6v-7.4L3.5 8.8Z" opacity=".76"/><path d="M20.5 8.8v6.8L12 20.2v-7.4l8.5-4Z" opacity=".95"/>`,
  },
  lock: {
    grad: ["#0EA5E9", "#0284C7"],
    line: `<rect x="4.6" y="10.5" width="14.8" height="10" rx="2.2"/><path d="M8.5 10.5V7.5a3.5 3.5 0 0 1 7 0v3"/>`,
    solid: `<path d="M8.5 10V7.5a3.5 3.5 0 0 1 7 0V10" fill="none" stroke="currentColor" stroke-width="2.2"/><rect x="4.6" y="10" width="14.8" height="10.5" rx="2.5"/>`,
  },
  unlock: {
    grad: ["#10B981", "#059669"],
    line: `<rect x="4.6" y="10.5" width="14.8" height="10" rx="2.2"/><path d="M8.5 10.5V7.5a3.5 3.5 0 0 1 6.8-1.1"/>`,
    solid: `<path d="M8.5 10V7.5a3.5 3.5 0 0 1 6.8-1.1" fill="none" stroke="currentColor" stroke-width="2.2"/><rect x="4.6" y="10" width="14.8" height="10.5" rx="2.5"/>`,
  },
  pin: {
    grad: ["#EF4444", "#F43F5E"],
    line: `<path d="m12 17 0 5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>`,
    solid: `<path d="M8 2h8a1.5 1.5 0 0 1 0 3h-.8v4.8l2.2 1.8V14H13v7l-1 1-1-1v-7H4.6v-2.4l2.2-1.8V5H6a1.5 1.5 0 0 1 2-3Z"/>`,
  },
  key: {
    grad: ["#F59E0B", "#EAB308"],
    line: `<circle cx="8" cy="14" r="4"/><path d="m10.8 11.2 8.2-8.2M16 6l2.5 2.5M18.5 3.5 21 6"/>`,
    solid: `<circle cx="8" cy="14" r="4.2"/><path d="m10.8 11.2 8.2-8.2M16 6l2.5 2.5" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>`,
  },
  shield: {
    grad: ["#10B981", "#0D9488"],
    line: `<path d="M12 3 4.4 6v5.7c0 4.8 3.2 8.3 7.6 9.6 4.4-1.3 7.6-4.8 7.6-9.6V6L12 3Z"/>`,
    solid: `<path d="M12 2.6 4.2 5.8v5.9c0 5.1 3.3 8.9 7.8 10.3 4.5-1.4 7.8-5.2 7.8-10.3V5.8L12 2.6Z"/>`,
  },
  upload: {
    grad: ["#3B82F6", "#06B6D4"],
    line: `<path d="M12 15V4"/><path d="m7.5 8.5 4.5-4.5 4.5 4.5"/><path d="M4 17v1.5A2 2 0 0 0 6 20.5h12a2 2 0 0 0 2-2V17"/>`,
    solid: `<path d="M12 15V4m-4.5 4.5L12 4l4.5 4.5M4 17v1.5A2 2 0 0 0 6 20.5h12a2 2 0 0 0 2-2V17" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  download: {
    grad: ["#0EA5E9", "#2563EB"],
    line: `<path d="M12 4v11"/><path d="m7.5 10.5 4.5 4.5 4.5-4.5"/><path d="M4 17v1.5A2 2 0 0 0 6 20.5h12a2 2 0 0 0 2-2V17"/>`,
    solid: `<path d="M12 4v11m-4.5-4.5L12 15l4.5-4.5M4 17v1.5A2 2 0 0 0 6 20.5h12a2 2 0 0 0 2-2V17" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  palette: {
    grad: ["#EC4899", "#8B5CF6"],
    line: `<circle cx="12" cy="12" r="9"/><circle cx="9" cy="10" r="1.2" fill="currentColor" stroke="none"/><circle cx="15" cy="10" r="1.2" fill="currentColor" stroke="none"/><circle cx="12" cy="15.5" r="1.2" fill="currentColor" stroke="none"/>`,
    solid: `<path d="M12 3a9 9 0 1 0 0 18 1.5 1.5 0 0 0 1.4-2.1 1.5 1.5 0 0 1 1.4-2.1H16a5 5 0 0 0 5-5A8.8 8.8 0 0 0 12 3Z"/>`,
  },
  dice: {
    grad: ["#8B5CF6", "#D946EF"],
    line: `<rect x="3.5" y="3.5" width="17" height="17" rx="3"/><circle cx="8.5" cy="8.5" r="1.2" fill="currentColor" stroke="none"/><circle cx="15.5" cy="8.5" r="1.2" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="8.5" cy="15.5" r="1.2" fill="currentColor" stroke="none"/><circle cx="15.5" cy="15.5" r="1.2" fill="currentColor" stroke="none"/>`,
    solid: `<rect x="3.5" y="3.5" width="17" height="17" rx="3.4"/><circle cx="8.5" cy="8.5" r="1.4" fill="rgba(0,0,0,.28)"/><circle cx="15.5" cy="15.5" r="1.4" fill="rgba(0,0,0,.28)"/><circle cx="12" cy="12" r="1.4" fill="rgba(0,0,0,.28)"/>`,
  },
  rocket: {
    grad: ["#F97316", "#EF4444"],
    line: `<path d="M12 2.8c3.6 3 5.2 7.2 5.2 11.4l-2.8 2.8H9.6l-2.8-2.8C6.8 10 8.4 5.8 12 2.8Z"/><circle cx="12" cy="9.5" r="1.6"/><path d="M6.8 14.2 4 17l2.8.8M17.2 14.2 20 17l-2.8.8M10.4 17l1.6 4.2 1.6-4.2"/>`,
    solid: `<path d="M12 2.6c3.7 3 5.4 7.3 5.4 11.6l-3 3H9.6l-3-3C6.6 9.9 8.3 5.6 12 2.6Z"/>`,
  },
  diff: {
    grad: ["#6366F1", "#3B82F6"],
    line: `<path d="M7 4v10M4 9h6M17 10v10M14 15h6" opacity=".9"/><path d="M14 6h6"/>`,
    solid: `<rect x="3" y="4" width="7.8" height="16" rx="2"/><rect x="13.2" y="4" width="7.8" height="16" rx="2" opacity=".68"/>`,
  },
  poster: {
    grad: ["#06B6D4", "#6366F1"],
    line: `<rect x="3.5" y="3.5" width="17" height="17" rx="2.6"/><path d="M7 8h10M7 12h6M7 16h4"/>`,
    solid: `<rect x="3.5" y="3.5" width="17" height="17" rx="3"/><path d="M7 8.5h10M7 12.5h6" stroke="rgba(0,0,0,.22)" stroke-width="2" stroke-linecap="round"/>`,
  },
  check: {
    grad: ["#22C55E", "#16A34A"],
    line: `<polyline points="20 6 9 17 4 12"/>`,
    solid: `<polyline points="20 6 9 17 4 12" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
};

/**
 * Render an icon using the currently active IconStyleMode ("precision" or "squircle").
 * For small inline UI icons (buttons, tags), pass forceLine=true to keep them razor-sharp.
 */
export function renderGlyph(
  key: GlyphKey,
  size = 16,
  forceMode?: IconStyleMode
): string {
  const spec = GLYPHS[key] ?? GLYPHS.file_other;
  const mode = forceMode ?? activeIconStyle;

  if (mode === "squircle") {
    const inner = Math.max(10, Math.round(size * 0.62));
    return `<span class="ts-ico ts-ico-squircle" style="width:${size}px;height:${size}px;background:linear-gradient(145deg,${spec.grad[0]},${spec.grad[1]});"><svg viewBox="0 0 24 24" width="${inner}" height="${inner}" fill="currentColor" stroke="none" stroke-linecap="round" stroke-linejoin="round">${spec.solid}</svg></span>`;
  }

  return `<span class="ts-ico ts-ico-linear" style="width:${size}px;height:${size}px;"><svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">${spec.line}</svg></span>`;
}

/** Custom ToolShelf App Brand Logo adapting to Precision (C) vs Apple Squircle (A) */
export function renderAppLogo(size = 24): string {
  if (activeIconStyle === "squircle") {
    const inner = Math.round(size * 0.62);
    return `<span class="ts-logo ts-logo-squircle" style="width:${size}px;height:${size}px;"><svg viewBox="0 0 24 24" width="${inner}" height="${inner}" fill="none"><rect x="3" y="5" width="18" height="4.2" rx="1.6" fill="#fff"/><rect x="3" y="10.8" width="10.5" height="8.2" rx="1.8" fill="#fff" opacity=".92"/><rect x="15.2" y="10.8" width="5.8" height="8.2" rx="1.8" fill="#67E8F9"/></svg></span>`;
  }
  const inner = Math.round(size * 0.64);
  return `<span class="ts-logo ts-logo-linear" style="width:${size}px;height:${size}px;"><svg viewBox="0 0 24 24" width="${inner}" height="${inner}" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><path d="M3.5 6.5h17M3.5 11.5h17M3.5 16.5h10M16 16.5h4.5"/><circle cx="19" cy="6.5" r="1.25" fill="currentColor" stroke="none"/></svg></span>`;
}

export function getFileKindGlyph(kind: string): GlyphKey {
  switch (kind) {
    case "image":
      return "file_image";
    case "pdf":
      return "file_pdf";
    case "archive":
      return "file_archive";
    case "executable":
      return "file_exe";
    case "text":
      return "file_text";
    case "folder":
      return "file_folder";
    default:
      return "file_other";
  }
}

export function getBuiltinGlyphKey(id: string): GlyphKey {
  switch (id) {
    case "builtin:cmd_shelf":
      return "bt_cmd_shelf";
    case "builtin:site_vault":
      return "bt_site_vault";
    case "builtin:glossary":
      return "bt_glossary";
    case "builtin:crypto_lock":
      return "bt_crypto_lock";
    case "builtin:pdf":
      return "bt_pdf";
    case "builtin:image":
      return "bt_image";
    case "builtin:file_tidy":
      return "bt_file_tidy";
    case "builtin:diff":
      return "bt_diff";
    case "builtin:qr_rmb":
      return "bt_qr_rmb";
    case "builtin:save_shelf":
      return "bt_save_shelf";
    case "builtin:path_guard":
      return "bt_path_guard";
    default:
      return "studio";
  }
}

/**
 * Legacy ICONS helper upgraded to ultra-crisp 1.55px Precision optical weight.
 */
export const ICONS = {
  get logo() {
    return renderAppLogo(22);
  },
  search: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><circle cx="10.8" cy="10.8" r="6.8"/><path d="m15.9 15.9 4.3 4.3"/><path d="M8.2 9.4a3.2 3.2 0 0 1 2.9-1.7" opacity=".55"/></svg>`,
  refresh: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/></svg>`,
  plus: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg>`,
  settings: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1.02 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/></svg>`,
  importDict: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="m8 11 4 4 4-4"/><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/></svg>`,
  exportFile: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M12 15V3"/><path d="m8 7 4-4 4 4"/><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/></svg>`,
  sun: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2m-7.07-14.93 1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M4.93 19.07l1.41-1.41m11.32-11.32 1.41-1.41"/></svg>`,
  moon: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>`,
  play: `<svg viewBox="0 0 24 24" width="13" height="13" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>`,
  shield: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3 4.4 6v5.7c0 4.8 3.2 8.3 7.6 9.6 4.4-1.3 7.6-4.8 7.6-9.6V6L12 3Z"/></svg>`,
  folder: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 7a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2V7Z"/></svg>`,
  copy: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>`,
  globe: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9.5"/><path d="M2.5 12h19"/><path d="M12 2.5a14.5 14.5 0 0 1 3.8 9.5 14.5 14.5 0 0 1-3.8 9.5 14.5 14.5 0 0 1-3.8-9.5 14.5 14.5 0 0 1 3.8-9.5z"/></svg>`,
  edit: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>`,
  trash: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/></svg>`,
  link: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>`,
  star: `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>`,
  starFilled: `<svg viewBox="0 0 24 24" width="14" height="14" fill="currentColor"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>`,
  close: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18M6 6l12 12"/></svg>`,
  atlas: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="3.5" width="7.2" height="7.2" rx="1.8"/><rect x="13.3" y="3.5" width="7.2" height="7.2" rx="1.8"/><rect x="13.3" y="13.3" width="7.2" height="7.2" rx="1.8"/><rect x="3.5" y="13.3" width="7.2" height="7.2" rx="1.8"/></svg>`,
  list: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><line x1="3" y1="6" x2="3.01" y2="6"/><line x1="3" y1="12" x2="3.01" y2="12"/><line x1="3" y1="18" x2="3.01" y2="18"/></svg>`,
  check: `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>`,
  warning: `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>`,
};

/**
 * Pure offline category SVG icons for Tool Atlas greyscale cards & unbound local apps.
 */
export function getCategorySvg(category: string): string {
  switch (category) {
    case "压缩解压":
      return renderGlyph("file_archive", 18, "precision");
    case "下载传输":
      return renderGlyph("download", 18, "precision");
    case "文件搜索与管理":
      return renderGlyph("search", 18, "precision");
    case "磁盘清理与卸载":
    case "磁盘清理":
      return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v6c0 1.66 3.58 3 8 3s8-1.34 8-3V6"/><path d="M4 12v6c0 1.66 3.58 3 8 3s8-1.34 8-3v-6"/></svg>`;
    case "截图录屏与剪贴板":
      return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2v14a2 2 0 0 0 2 2h14"/><path d="M18 22V8a2 2 0 0 0-2-2H2"/></svg>`;
    case "影音与图像":
      return renderGlyph("bt_image", 18, "precision");
    case "文档与文本编辑":
      return renderGlyph("file_text", 18, "precision");
    case "系统增强与桌面效率":
      return renderGlyph("workflows", 18, "precision");
    case "硬件检测与启动盘":
      return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v4m6-4v4M9 18v4m6-4v4M2 9h4m-4 6h4m12-6h4m-4 6h4"/></svg>`;
    case "进程诊断与网络工具":
      return renderGlyph("bt_path_guard", 18, "precision");
    case "开发与数据调试":
      return renderGlyph("dev", 18, "precision");
    case "安全加密与备份同步":
      return renderGlyph("bt_crypto_lock", 18, "precision");
    default:
      return renderGlyph("studio", 18, "precision");
  }
}

export function escapeHtml(str: string): string {
  return str
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/**
 * Highlight matched search term inside plain text safely (HTML-escaped).
 */
export function highlightText(text: string, query: string): string {
  const q = query.trim();
  if (!q) return escapeHtml(text);
  const lowerText = text.toLowerCase();
  const lowerQ = q.toLowerCase();
  const idx = lowerText.indexOf(lowerQ);
  if (idx === -1) return escapeHtml(text);

  const before = escapeHtml(text.slice(0, idx));
  const match = escapeHtml(text.slice(idx, idx + q.length));
  const after = highlightText(text.slice(idx + q.length), q);
  return `${before}<mark class="ts-mark">${match}</mark>${after}`;
}
