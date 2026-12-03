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

/** `magpie_detect::ContentType`: what a text clip is beyond being text. */
export type ContentType =
  | 'color'
  | 'json'
  | 'code'
  | 'table'
  | 'html'
  | 'markdown'
  | 'email'
  | 'phone'
  | 'dateTime'
  | 'math'
  | 'path'
  | 'taxId'
  | 'pix'
  | 'tracking'
  | 'coordinates'
  | 'jwt'
  | 'base64';

/** `magpie_detect::Sensitive`: the kind of secret a clip holds. */
export type Sensitive =
  'privateKey' | 'apiKey' | 'token' | 'cardNumber' | 'cpf' | 'password' | 'secret';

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
  contentType: ContentType | null;
  /** Set for secrets, whose content stays hidden until the user reveals it. */
  sensitive: Sensitive | null;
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
  /** The text read from an image, once read, if it held any. */
  imageText: string | null;
  /** What the assistant says an image shows, once described. */
  imageDescription: string | null;
}

/** What a search finds beyond its own words (`ai::MeaningMatches`). */
export interface MeaningMatches {
  /** Clips with every word of the search translated to English, newest first. */
  translated: ClipSummary[];
  /** Clips related by meaning to the search or its translation, closest first. */
  related: ClipSummary[];
}

/** `magpie_core::PickAction` */
export type PickAction = 'paste' | 'copy';

/** `magpie_core::SecretHandling` */
export type SecretHandling = 'forgetSoon' | 'dontSave' | 'keep';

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
  secrets: SecretHandling;
  /** Whether Magpie looks for newer versions on its own. */
  checkForUpdates: boolean;
  /** Whether Magpie's local AI is on. */
  localAi: boolean;
  /** Whether its assistant may run on the graphics card. */
  localAiGpu: boolean;
}

/** Where Magpie's local AI stands. */
export type AiPhase =
  | { phase: 'off' }
  | { phase: 'downloading'; done: number; total: number }
  | { phase: 'loading' }
  | { phase: 'ready' }
  | { phase: 'failed'; error: string }
  | { phase: 'unavailable' };

/** What local AI can do right now. */
export type AiCapability = 'imageText' | 'meaning' | 'assistant';

export type AiStatus = AiPhase & {
  /** What turning it on downloads at most, in bytes. */
  downloadSize: number;
  /** Whether every file it needs is already here. */
  installed: boolean;
  /** What its files take on disk now, in bytes. */
  usedBytes: number;
  /** Files in use when deleted, freed the next time Magpie starts. */
  removalPending: boolean;
  /** Whether the assistant may use the graphics card. */
  gpu: boolean;
  ready: Record<AiCapability, boolean>;
  /** Why a part did not start, while the others work. */
  problem: string | null;
};

/** A newer version of Magpie, ready to install. */
export interface AvailableUpdate {
  version: string;
  /** The release notes, when the release has any. */
  notes: string | null;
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
  /** How long secrets stay when they are forgotten soon. */
  secretLifetimeMinutes: number;
  /** Whether the history is encrypted on disk. */
  historyEncrypted: boolean;
}
