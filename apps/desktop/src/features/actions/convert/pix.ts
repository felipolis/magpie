/**
 * Pix "copia e cola" codes: who is paid, how much, and whether the code is
 * intact. The code is EMV QR data: fields of a two-digit id, a two-digit
 * length and a value, closed by a CRC16 checksum.
 */

export interface PixPayment {
  /** The Pix key: an email, phone, CPF/CNPJ or random key. */
  key: string | null;
  recipient: string | null;
  city: string | null;
  /** The amount in reais, when the code fixes one. */
  amount: number | null;
  description: string | null;
  /** Whether the checksum matches, so the code was not cut or altered. */
  intact: boolean;
}

const ID_LENGTH = 2;
const SIZE_LENGTH = 2;
const FIELD = {
  account: '26',
  amount: '54',
  recipient: '59',
  city: '60',
} as const;
const ACCOUNT_FIELD = { key: '01', description: '02' } as const;
const CRC_FIELD = '6304';
const CRC_HEX_DIGITS = 4;

/** Splits EMV data into its fields, or `null` when it is malformed. */
function fields(data: string): Map<string, string> | null {
  const result = new Map<string, string>();
  let index = 0;
  while (index < data.length) {
    const id = data.slice(index, index + ID_LENGTH);
    const size = Number(data.slice(index + ID_LENGTH, index + ID_LENGTH + SIZE_LENGTH));
    const start = index + ID_LENGTH + SIZE_LENGTH;
    if (id.length < ID_LENGTH || !Number.isInteger(size) || start + size > data.length) {
      return null;
    }
    result.set(id, data.slice(start, start + size));
    index = start + size;
  }
  return result;
}

/** CRC-16/CCITT-FALSE, the checksum the Pix standard specifies. */
function crc16(data: string): string {
  let crc = 0xffff;
  for (const byte of new TextEncoder().encode(data)) {
    crc ^= byte << 8;
    for (let bit = 0; bit < 8; bit += 1) {
      crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff;
    }
  }
  return crc.toString(16).toUpperCase().padStart(CRC_HEX_DIGITS, '0');
}

export function parsePix(code: string): PixPayment | null {
  const text = code.trim();
  const top = fields(text);
  if (!top) {
    return null;
  }
  const account = fields(top.get(FIELD.account) ?? '');
  const amount = top.get(FIELD.amount);
  const checksumStart = text.length - CRC_HEX_DIGITS;
  return {
    key: account?.get(ACCOUNT_FIELD.key) ?? null,
    description: account?.get(ACCOUNT_FIELD.description) ?? null,
    recipient: top.get(FIELD.recipient) ?? null,
    city: top.get(FIELD.city) ?? null,
    amount: amount === undefined ? null : Number(amount),
    intact:
      text.slice(checksumStart - CRC_FIELD.length, checksumStart) === CRC_FIELD &&
      crc16(text.slice(0, checksumStart)) === text.slice(checksumStart).toUpperCase(),
  };
}
