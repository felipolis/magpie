/** Tables copied from spreadsheets (tab-separated) or as CSV, rewritten as other formats. */

export type Rows = string[][];

/** Reads tab-separated rows, or CSV with quoted fields, into cells. */
export function parseTable(text: string): Rows {
  const lines = text.replace(/\r\n?/g, '\n').replace(/\n+$/, '');
  return lines.includes('\t') ? lines.split('\n').map((line) => line.split('\t')) : parseCsv(lines);
}

/** RFC 4180 CSV: fields may be quoted, with "" for a quote inside. */
function parseCsv(text: string): Rows {
  const rows: Rows = [];
  let row: string[] = [];
  let field = '';
  let quoted = false;
  for (let index = 0; index < text.length; index += 1) {
    const char = text.charAt(index);
    if (quoted) {
      if (char === '"' && text[index + 1] === '"') {
        field += '"';
        index += 1;
      } else if (char === '"') {
        quoted = false;
      } else {
        field += char;
      }
    } else if (char === '"') {
      quoted = true;
    } else if (char === ',') {
      row.push(field);
      field = '';
    } else if (char === '\n') {
      row.push(field);
      rows.push(row);
      row = [];
      field = '';
    } else {
      field += char;
    }
  }
  row.push(field);
  rows.push(row);
  return rows;
}

/** A Markdown table, the first row as its header. */
export function toMarkdownTable(rows: Rows): string {
  const width = Math.max(...rows.map((row) => row.length));
  const cells = (row: string[]): string =>
    `| ${Array.from({ length: width }, (_, index) => (row[index] ?? '').replaceAll('|', '\\|').trim()).join(' | ')} |`;
  const [header = [], ...body] = rows;
  return [
    cells(header),
    `| ${Array.from({ length: width }, () => '---').join(' | ')} |`,
    ...body.map(cells),
  ].join('\n');
}

export function toCsv(rows: Rows): string {
  const field = (value: string): string =>
    /[",\n]/.test(value) ? `"${value.replaceAll('"', '""')}"` : value;
  return rows.map((row) => row.map(field).join(',')).join('\n');
}

/** An array of objects keyed by the first row. */
export function toJsonRecords(rows: Rows): string {
  const [header = [], ...body] = rows;
  const records = body.map((row) =>
    Object.fromEntries(header.map((key, index) => [key.trim(), row[index] ?? ''])),
  );
  return JSON.stringify(records, null, 2);
}
