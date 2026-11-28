/**
 * The data the Rust side sends and receives. Each type mirrors a Rust type
 * named in its comment; field names are the camelCase serde produces.
 */

/** `magpie_core::ClipId` */
export type ClipId = number;
/** `magpie_core::SourceId` */
export type SourceId = number;
/** Milliseconds since the Unix epoch (`magpie_core::Timestamp`). */
export type Timestamp = number;

/** `magpie_core::ClipKind` */
export type ClipKind = 'text' | 'link' | 'image' | 'files';

/** `magpie_core::ClipFilter` */
export type ClipFilter = 'all' | 'text' | 'links' | 'images' | 'files' | 'pinned';

/** `magpie_core::ClipQuery` */
export interface ClipQuery {
  search: string;
  filter: ClipFilter;
  offset: number;
  limit: number;
}

/** `magpie_core::ImageSize` */
export interface ImageSize {
  width: number;
  height: number;
}

/** `magpie_core::SourceSummary` */
export interface SourceSummary {
  id: SourceId;
  name: string;
  identity: string;
  hasIcon: boolean;
}

/** `magpie_core::ClipSummary` */
export interface ClipSummary {
  id: ClipId;
  kind: ClipKind;
  summary: string;
  hasFormatting: boolean;
  image: ImageSize | null;
  fileCount: number;
  source: SourceSummary | null;
  pinned: boolean;
  createdAt: Timestamp;
  copiedAt: Timestamp;
  copyCount: number;
  sizeBytes: number;
}

/** `magpie_core::FileEntry` */
export interface FileEntry {
  path: string;
  name: string;
  exists: boolean;
}

/** `magpie_core::ClipDetail` */
export interface ClipDetail extends ClipSummary {
  text: string | null;
  textTruncated: boolean;
  html: string | null;
  files: FileEntry[];
}

/** `magpie_core::PickAction` */
export type PickAction = 'paste' | 'copy';

/** `magpie_core::Theme` */
export type Theme = 'system' | 'light' | 'dark';

/** `magpie_core::IgnoredApp` */
export interface IgnoredApp {
  identity: string;
  name: string;
}

/** `magpie_core::Settings` */
export interface Settings {
  shortcut: string;
  historyLimit: number;
  retentionDays: number | null;
  theme: Theme;
  capturePaused: boolean;
  ignoredApps: IgnoredApp[];
  pickAction: PickAction;
  /** Whether the magpie floats on the screen. */
  showWidget: boolean;
}

/** An inclusive range of accepted values. */
export interface Limit {
  min: number;
  max: number;
}

/** `commands::settings::SettingsView` */
export interface SettingsView {
  settings: Settings;
  launchAtLogin: boolean;
  shortcutRegistered: boolean;
  defaultShortcut: string;
  limits: {
    historyLimit: Limit;
    retentionDays: Limit;
  };
  /** Why Magpie cannot paste into other applications here, if it cannot. */
  pasteUnavailable: string | null;
}
