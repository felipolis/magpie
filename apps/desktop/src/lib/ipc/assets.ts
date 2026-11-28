/**
 * URLs of images served by the `magpie:` protocol (`src-tauri/src/assets.rs`).
 */
import { convertFileSrc } from '@tauri-apps/api/core';

import type { ClipId, SourceId } from './types';

const SCHEME = 'magpie';

export function clipImageUrl(id: ClipId): string {
  return convertFileSrc(`clips/${String(id)}/image`, SCHEME);
}

export function clipThumbnailUrl(id: ClipId): string {
  return convertFileSrc(`clips/${String(id)}/thumbnail`, SCHEME);
}

export function sourceIconUrl(id: SourceId): string {
  return convertFileSrc(`sources/${String(id)}/icon`, SCHEME);
}
