/** Base64 and JSON Web Tokens, decoded into something people can read. */

const JSON_INDENT = 2;
const MILLIS_PER_SECOND = 1000;

function decodeBytes(base64: string): string {
  const standard = base64.replaceAll('-', '+').replaceAll('_', '/');
  const padded = standard.padEnd(Math.ceil(standard.length / 4) * 4, '=');
  const bytes = Uint8Array.from(atob(padded), (char) => char.charCodeAt(0));
  return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
}

export function decodeBase64(text: string): string {
  return decodeBytes(text.trim());
}

export interface DecodedToken {
  header: string;
  payload: string;
  /** When the token stops being valid, if it says. */
  expiresAt: Date | null;
}

export function decodeJwt(token: string): DecodedToken | null {
  const [header, payload] = token.trim().split('.');
  if (header === undefined || payload === undefined) {
    return null;
  }
  try {
    const claims = JSON.parse(decodeBytes(payload)) as { exp?: unknown };
    return {
      header: JSON.stringify(JSON.parse(decodeBytes(header)), null, JSON_INDENT),
      payload: JSON.stringify(claims, null, JSON_INDENT),
      expiresAt: typeof claims.exp === 'number' ? new Date(claims.exp * MILLIS_PER_SECOND) : null,
    };
  } catch {
    return null;
  }
}
