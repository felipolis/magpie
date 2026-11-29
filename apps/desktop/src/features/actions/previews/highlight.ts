/**
 * Syntax highlighting with highlight.js, limited to the languages people
 * copy most so the bundle stays small.
 */
import hljs from 'highlight.js/lib/core';
import bash from 'highlight.js/lib/languages/bash';
import cpp from 'highlight.js/lib/languages/cpp';
import csharp from 'highlight.js/lib/languages/csharp';
import css from 'highlight.js/lib/languages/css';
import go from 'highlight.js/lib/languages/go';
import java from 'highlight.js/lib/languages/java';
import javascript from 'highlight.js/lib/languages/javascript';
import json from 'highlight.js/lib/languages/json';
import kotlin from 'highlight.js/lib/languages/kotlin';
import markdown from 'highlight.js/lib/languages/markdown';
import php from 'highlight.js/lib/languages/php';
import python from 'highlight.js/lib/languages/python';
import ruby from 'highlight.js/lib/languages/ruby';
import rust from 'highlight.js/lib/languages/rust';
import sql from 'highlight.js/lib/languages/sql';
import swift from 'highlight.js/lib/languages/swift';
import typescript from 'highlight.js/lib/languages/typescript';
import xml from 'highlight.js/lib/languages/xml';
import yaml from 'highlight.js/lib/languages/yaml';

const LANGUAGES = {
  bash,
  cpp,
  csharp,
  css,
  go,
  java,
  javascript,
  json,
  kotlin,
  markdown,
  php,
  python,
  ruby,
  rust,
  sql,
  swift,
  typescript,
  xml,
  yaml,
};

for (const [name, language] of Object.entries(LANGUAGES)) {
  hljs.registerLanguage(name, language);
}

export interface Highlighted {
  /** Markup with the text escaped and tokens wrapped in `hljs-*` spans. */
  html: string;
  /** The language's display name, when it was detected or given. */
  language: string | null;
}

/** Highlights code in the given language, or in the one that fits best. */
export function highlight(code: string, language?: keyof typeof LANGUAGES): Highlighted {
  const result = language
    ? hljs.highlight(code, { language, ignoreIllegals: true })
    : hljs.highlightAuto(code);
  const name = result.language ? hljs.getLanguage(result.language)?.name : undefined;
  return { html: result.value, language: name ?? null };
}

export type HighlightLanguage = keyof typeof LANGUAGES;
