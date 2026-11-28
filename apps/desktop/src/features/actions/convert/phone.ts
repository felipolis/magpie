/** Phone numbers as links: a call, or a WhatsApp chat when the country is known. */

export function telUrl(text: string): string {
  const number = text.trim().replace(/[^\d+]/g, '');
  return `tel:${number}`;
}

/** A WhatsApp link needs the country code, so only numbers written with `+` get one. */
export function whatsAppUrl(text: string): string | null {
  const trimmed = text.trim();
  return trimmed.startsWith('+') ? `https://wa.me/${trimmed.replace(/\D/g, '')}` : null;
}
