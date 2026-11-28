/**
 * What can be done with a clip, depending on what it is: converting it
 * (the result opens in the compose panel, to check before pasting) or
 * opening what it points at.
 */
import ArrowRightLeft from '@lucide/svelte/icons/arrow-right-left';
import Calculator from '@lucide/svelte/icons/calculator';
import ExternalLink from '@lucide/svelte/icons/external-link';
import FolderSearch from '@lucide/svelte/icons/folder-search';
import Mail from '@lucide/svelte/icons/mail';
import MapIcon from '@lucide/svelte/icons/map';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import Package from '@lucide/svelte/icons/package';
import Phone from '@lucide/svelte/icons/phone';
import ScanText from '@lucide/svelte/icons/scan-text';
import Scissors from '@lucide/svelte/icons/scissors';
import Shrink from '@lucide/svelte/icons/shrink';
import Expand from '@lucide/svelte/icons/expand';
import type { Component } from 'svelte';

import { openUrl, revealPath } from '$lib/ipc/commands';
import type { ClipDetail } from '$lib/ipc/types';

import { parseColor, toHex, toHsl, toRgb } from './convert/color';
import { parseDateTime, toIso, toLocal, toUnixSeconds } from './convert/date-time';
import { digitsOnly, formatTaxId } from './convert/documents';
import { decodeBase64, decodeJwt } from './convert/encoding';
import { formatJson, jsonProblem, minifyJson } from './convert/json';
import { hasTracking, stripTracking } from './convert/link';
import { evaluate, formatResult } from './convert/math';
import { telUrl, whatsAppUrl } from './convert/phone';
import { parseTable, toCsv, toJsonRecords, toMarkdownTable } from './convert/table';

/** Turns the clip's text into another text, shown before it is pasted. */
export interface ConvertAction {
  kind: 'convert';
  id: string;
  label: string;
  icon: Component;
  convert: (text: string) => string;
}

/** Opens what the clip points at in another app. */
export interface OpenAction {
  kind: 'open';
  id: string;
  label: string;
  icon: Component;
  open: () => Promise<void>;
}

export type ClipAction = ConvertAction | OpenAction;

function convert(
  id: string,
  label: string,
  icon: Component,
  fn: (text: string) => string,
): ConvertAction {
  return { kind: 'convert', id, label, icon, convert: fn };
}

function open(id: string, label: string, icon: Component, fn: () => Promise<void>): OpenAction {
  return { kind: 'open', id, label, icon, open: fn };
}

const CORREIOS_TRACKING = 'https://rastreamento.correios.com.br/app/index.php?objetos=';
const MAP_ZOOM = 16;

/**
 * The actions that apply to a clip. A text cut short for the preview gets
 * none: converting part of it would paste the wrong thing.
 */
export function clipActions(clip: ClipDetail): ClipAction[] {
  if (clip.textTruncated) {
    return [];
  }
  const text = (clip.text ?? '').trim();
  if (clip.kind === 'link') {
    return [
      open('open-link', 'Open', ExternalLink, () => openUrl(text)),
      ...(hasTracking(text)
        ? [convert('strip-tracking', 'Without tracking', Scissors, stripTracking)]
        : []),
    ];
  }
  if (clip.kind === 'image') {
    const imageText = clip.imageText;
    return imageText ? [convert('image-text', 'Text in image', ScanText, () => imageText)] : [];
  }
  if (clip.kind === 'files') {
    const first = clip.files.find((file) => file.exists);
    return first
      ? [open('reveal-file', 'Show in folder', FolderSearch, () => revealPath(first.path))]
      : [];
  }
  switch (clip.contentType) {
    case 'color':
      return parseColor(text)
        ? [
            convert('as-hex', 'As HEX', ArrowRightLeft, (value) => colorAs(value, toHex)),
            convert('as-rgb', 'As RGB', ArrowRightLeft, (value) => colorAs(value, toRgb)),
            convert('as-hsl', 'As HSL', ArrowRightLeft, (value) => colorAs(value, toHsl)),
          ]
        : [];
    case 'json':
      return jsonProblem(text)
        ? []
        : [
            convert('format-json', 'Format', Expand, formatJson),
            convert('minify-json', 'Compact', Shrink, minifyJson),
          ];
    case 'table':
      return [
        convert('table-markdown', 'As Markdown', ArrowRightLeft, (value) =>
          toMarkdownTable(parseTable(value)),
        ),
        convert('table-csv', 'As CSV', ArrowRightLeft, (value) => toCsv(parseTable(value))),
        convert('table-json', 'As JSON', ArrowRightLeft, (value) =>
          toJsonRecords(parseTable(value)),
        ),
      ];
    case 'email':
      return [
        open('write-email', 'Write an email', Mail, () =>
          openUrl(`mailto:${text.replace(/^mailto:/, '')}`),
        ),
      ];
    case 'phone': {
      const whatsApp = whatsAppUrl(text);
      return [
        open('call', 'Call', Phone, () => openUrl(telUrl(text))),
        ...(whatsApp ? [open('whatsapp', 'WhatsApp', MessageCircle, () => openUrl(whatsApp))] : []),
      ];
    }
    case 'dateTime':
      return parseDateTime(text)
        ? [
            convert('as-unix', 'As Unix time', ArrowRightLeft, (value) =>
              dateAs(value, toUnixSeconds),
            ),
            convert('as-iso', 'As ISO 8601', ArrowRightLeft, (value) => dateAs(value, toIso)),
            convert('as-local', 'As written here', ArrowRightLeft, (value) =>
              dateAs(value, toLocal),
            ),
          ]
        : [];
    case 'math':
      return evaluate(text) === null
        ? []
        : [
            convert('result', 'Result', Calculator, (value) =>
              formatResult(evaluate(value) ?? 0, value),
            ),
          ];
    case 'path':
      return [open('reveal-path', 'Show in folder', FolderSearch, () => revealPath(text))];
    case 'taxId':
      return [
        convert('with-punctuation', 'With punctuation', ArrowRightLeft, formatTaxId),
        convert('digits-only', 'Digits only', ArrowRightLeft, digitsOnly),
      ];
    case 'tracking':
      return [
        open('track', 'Track at Correios', Package, () =>
          openUrl(CORREIOS_TRACKING + encodeURIComponent(text.toUpperCase())),
        ),
      ];
    case 'coordinates': {
      const [latitude, longitude] = text.split(/\s*[,;]\s*/);
      return [
        open('open-map', 'Open map', MapIcon, () =>
          openUrl(
            `https://www.openstreetmap.org/?mlat=${String(latitude)}&mlon=${String(longitude)}#map=${String(MAP_ZOOM)}/${String(latitude)}/${String(longitude)}`,
          ),
        ),
      ];
    }
    case 'jwt':
      return decodeJwt(text)
        ? [
            convert(
              'decode-jwt',
              'Decoded claims',
              ArrowRightLeft,
              (value) => decodeJwt(value)?.payload ?? value,
            ),
          ]
        : [];
    case 'base64':
      return [convert('decode-base64', 'Decode', ArrowRightLeft, decodeBase64)];
    case 'code':
    case 'html':
    case 'markdown':
    case 'pix':
    case null:
      return [];
  }
}

function colorAs(text: string, write: typeof toHex): string {
  const color = parseColor(text);
  return color ? write(color) : text;
}

function dateAs(text: string, write: (date: Date) => string): string {
  const date = parseDateTime(text);
  return date ? write(date) : text;
}
