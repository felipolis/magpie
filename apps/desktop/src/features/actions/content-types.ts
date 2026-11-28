/** How each kind of content and each kind of secret is named and drawn. */
import Binary from '@lucide/svelte/icons/binary';
import Braces from '@lucide/svelte/icons/braces';
import Calculator from '@lucide/svelte/icons/calculator';
import CalendarClock from '@lucide/svelte/icons/calendar-clock';
import CodeXml from '@lucide/svelte/icons/code-xml';
import FileText from '@lucide/svelte/icons/file-text';
import FolderOpen from '@lucide/svelte/icons/folder-open';
import IdCard from '@lucide/svelte/icons/id-card';
import KeyRound from '@lucide/svelte/icons/key-round';
import Mail from '@lucide/svelte/icons/mail';
import MapPin from '@lucide/svelte/icons/map-pin';
import Package from '@lucide/svelte/icons/package';
import Palette from '@lucide/svelte/icons/palette';
import Phone from '@lucide/svelte/icons/phone';
import QrCode from '@lucide/svelte/icons/qr-code';
import Table from '@lucide/svelte/icons/table';
import type { Component } from 'svelte';

import type { ContentType, Sensitive } from '$lib/ipc/types';

export interface ContentPresentation {
  label: string;
  icon: Component;
}

const CONTENT: Readonly<Record<ContentType, ContentPresentation>> = {
  color: { label: 'Color', icon: Palette },
  json: { label: 'JSON', icon: Braces },
  code: { label: 'Code', icon: CodeXml },
  table: { label: 'Table', icon: Table },
  html: { label: 'HTML', icon: CodeXml },
  markdown: { label: 'Markdown', icon: FileText },
  email: { label: 'Email', icon: Mail },
  phone: { label: 'Phone', icon: Phone },
  dateTime: { label: 'Date', icon: CalendarClock },
  math: { label: 'Calculation', icon: Calculator },
  path: { label: 'Path', icon: FolderOpen },
  taxId: { label: 'CPF or CNPJ', icon: IdCard },
  pix: { label: 'Pix', icon: QrCode },
  tracking: { label: 'Tracking code', icon: Package },
  coordinates: { label: 'Location', icon: MapPin },
  jwt: { label: 'Token', icon: KeyRound },
  base64: { label: 'Base64', icon: Binary },
};

export function contentPresentation(type: ContentType): ContentPresentation {
  return CONTENT[type];
}

const SECRETS: Readonly<Record<Sensitive, string>> = {
  privateKey: 'private key',
  apiKey: 'API key',
  token: 'access token',
  cardNumber: 'card number',
  cpf: 'CPF',
  password: 'password',
  secret: 'secret',
};

/** "API key", "password": what a hidden clip is said to be. */
export function secretName(secret: Sensitive): string {
  return SECRETS[secret];
}
