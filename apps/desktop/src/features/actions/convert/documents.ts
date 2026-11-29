/** Brazilian CPF and CNPJ numbers, with or without their punctuation. */

const CPF_DIGITS = 11;

export function digitsOnly(text: string): string {
  return text.replace(/\D/g, '');
}

/** `52998224725` becomes `529.982.247-25`; a CNPJ gets its own mask. */
export function formatTaxId(text: string): string {
  const digits = digitsOnly(text);
  return digits.length === CPF_DIGITS
    ? digits.replace(/^(\d{3})(\d{3})(\d{3})(\d{2})$/, '$1.$2.$3-$4')
    : digits.replace(/^(\d{2})(\d{3})(\d{3})(\d{4})(\d{2})$/, '$1.$2.$3/$4-$5');
}
