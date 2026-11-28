import { describe, expect, it } from 'vitest';

import { parseColor, toHex, toHsl, toRgb } from './color';
import { parseDateTime, toUnixSeconds } from './date-time';
import { digitsOnly, formatTaxId } from './documents';
import { decodeBase64, decodeJwt } from './encoding';
import { formatJson, jsonProblem, minifyJson } from './json';
import { hasTracking, stripTracking } from './link';
import { evaluate, formatResult } from './math';
import { telUrl, whatsAppUrl } from './phone';
import { parsePix } from './pix';
import { parseTable, toCsv, toJsonRecords, toMarkdownTable } from './table';
import { joinLines, removeDuplicateLines, tidySpaces, toTitleCase } from './text';

describe('json', () => {
  it('formats and compacts', () => {
    expect(formatJson('{"a":[1,2]}')).toBe('{\n  "a": [\n    1,\n    2\n  ]\n}');
    expect(minifyJson('{ "a" : 1 }')).toBe('{"a":1}');
  });

  it('points at the line of an error', () => {
    expect(jsonProblem('{"a": 1}')).toBeNull();
    expect(jsonProblem('{\n"a": 1,\n}')?.line).toBe(3);
  });
});

describe('color', () => {
  it('reads every notation into the same colour', () => {
    // HSL percentages are whole numbers, so they round each channel a little.
    const ROUNDING = 2;
    for (const text of ['#1fa39a', 'rgb(31, 163, 154)', 'rgb(31 163 154)', 'hsl(176 68% 38%)']) {
      const color = parseColor(text);
      for (const [channel, expected] of [
        [color?.r, 31],
        [color?.g, 163],
        [color?.b, 154],
      ] as const) {
        expect(Math.abs((channel ?? Number.NaN) - expected), text).toBeLessThanOrEqual(ROUNDING);
      }
    }
  });

  it('writes each notation', () => {
    const teal = { r: 31, g: 163, b: 154, a: 1 };
    expect(toHex(teal)).toBe('#1FA39A');
    expect(toRgb(teal)).toBe('rgb(31 163 154)');
    expect(toHsl(teal)).toBe('hsl(176 68% 38%)');
    expect(toRgb({ ...teal, a: 0.5 })).toBe('rgb(31 163 154 / 0.5)');
  });

  it('expands short hex', () => {
    expect(parseColor('#fff')).toEqual({ r: 255, g: 255, b: 255, a: 1 });
  });
});

describe('table', () => {
  const rows = parseTable('Name\tAge\nAna\t31\nRui\t28');

  it('reads spreadsheet rows and quoted CSV', () => {
    expect(rows).toEqual([
      ['Name', 'Age'],
      ['Ana', '31'],
      ['Rui', '28'],
    ]);
    expect(parseTable('a,"b, c"\n1,"say ""hi"""')).toEqual([
      ['a', 'b, c'],
      ['1', 'say "hi"'],
    ]);
  });

  it('writes Markdown, CSV and JSON', () => {
    expect(toMarkdownTable(rows)).toBe('| Name | Age |\n| --- | --- |\n| Ana | 31 |\n| Rui | 28 |');
    expect(toCsv([['a', 'b, c']])).toBe('a,"b, c"');
    expect(JSON.parse(toJsonRecords(rows))).toEqual([
      { Name: 'Ana', Age: '31' },
      { Name: 'Rui', Age: '28' },
    ]);
  });
});

describe('date and time', () => {
  it('reads timestamps, ISO and day-first dates', () => {
    expect(parseDateTime('1795876500')?.getTime()).toBe(1_795_876_500_000);
    expect(parseDateTime('1795876500000')?.getTime()).toBe(1_795_876_500_000);
    expect(parseDateTime('2026-11-28T14:30:00Z')?.toISOString()).toBe('2026-11-28T14:30:00.000Z');
    const dayFirst = parseDateTime('28/11/2026 14:30');
    expect([dayFirst?.getDate(), dayFirst?.getMonth(), dayFirst?.getHours()]).toEqual([28, 10, 14]);
    expect(parseDateTime('soon')).toBeNull();
  });

  it('writes Unix seconds', () => {
    expect(toUnixSeconds(new Date(1_795_876_500_999))).toBe('1795876500');
  });
});

describe('math', () => {
  it.each([
    ['12*3,5 + 10', 52],
    ['(2 + 3) / 4', 1.25],
    ['100 - 15%', 85],
    ['200 + 10%', 220],
    ['2^10', 1024],
    ['-3 + 5', 2],
    ['1,000.5 * 2', 2001],
    ['10 ÷ 4 × 2', 5],
  ])('%s = %d', (expression, result) => {
    expect(evaluate(expression)).toBeCloseTo(result);
  });

  it('refuses what is not arithmetic', () => {
    for (const expression of ['2 +', '1 / 0', 'alert(1)', '(1 + 2']) {
      expect(evaluate(expression), expression).toBeNull();
    }
  });

  it('writes results without floating-point noise', () => {
    expect(formatResult(0.1 + 0.2, '0.1 + 0.2')).toBe('0.3');
  });

  it('writes decimals the way the expression did', () => {
    expect(formatResult(46.2, '12*3,5 + 10%')).toBe('46,2');
    expect(formatResult(46.2, '12*3.5 + 10%')).toBe('46.2');
    expect(formatResult(1000.5, '1,000.25 + 0.25')).toBe('1000.5');
  });
});

describe('links', () => {
  it('removes only tracking parameters', () => {
    const url = 'https://example.com/page?id=7&utm_source=news&fbclid=abc';
    expect(hasTracking(url)).toBe(true);
    expect(stripTracking(url)).toBe('https://example.com/page?id=7');
    expect(hasTracking('https://example.com/page?id=7')).toBe(false);
  });
});

describe('documents', () => {
  it('formats CPF and CNPJ', () => {
    expect(formatTaxId('52998224725')).toBe('529.982.247-25');
    expect(formatTaxId('11222333000181')).toBe('11.222.333/0001-81');
    expect(digitsOnly('529.982.247-25')).toBe('52998224725');
  });
});

describe('pix', () => {
  // The example in the Banco Central's Pix manual.
  const example =
    '00020126580014br.gov.bcb.pix0136123e4567-e12b-12d1-a456-4266554400005204000053039865802BR5913Fulano de Tal6008BRASILIA62070503***63041D3D';

  it('reads who is paid and checks the code is intact', () => {
    expect(parsePix(example)).toEqual({
      key: '123e4567-e12b-12d1-a456-426655440000',
      description: null,
      recipient: 'Fulano de Tal',
      city: 'BRASILIA',
      amount: null,
      intact: true,
    });
  });

  it('notices an altered code', () => {
    expect(parsePix(example.replace('Fulano', 'Golpes'))?.intact).toBe(false);
  });
});

/** Base64 of UTF-8 text, as other programs write it. */
function encodeBase64(text: string): string {
  const bytes = new TextEncoder().encode(text);
  return btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join(''));
}

describe('encoding', () => {
  it('round-trips Base64 with accents', () => {
    expect(decodeBase64(encodeBase64('Pêga-rabuda'))).toBe('Pêga-rabuda');
  });

  it('decodes a token and its expiry', () => {
    const token = `${encodeBase64('{"alg":"HS256"}')}.${encodeBase64('{"sub":"ana","exp":1795876500}')}.signature`;
    const decoded = decodeJwt(token);
    expect(decoded?.expiresAt?.getTime()).toBe(1_795_876_500_000);
    expect(decoded?.payload).toContain('"sub": "ana"');
  });
});

describe('phone', () => {
  it('builds call and WhatsApp links', () => {
    expect(telUrl('+55 11 98765-4321')).toBe('tel:+5511987654321');
    expect(whatsAppUrl('+55 11 98765-4321')).toBe('https://wa.me/5511987654321');
    expect(whatsAppUrl('(11) 98765-4321')).toBeNull();
  });
});

describe('text', () => {
  it('changes case, spacing and lines', () => {
    expect(toTitleCase('olá, MUNDO da pêga')).toBe('Olá, Mundo Da Pêga');
    expect(tidySpaces('  a   b \n\n\n\nc  ')).toBe('a b\n\nc');
    expect(joinLines('one\n  two\n\nthree')).toBe('one two three');
    expect(removeDuplicateLines('a\nb\na')).toBe('a\nb');
  });
});
