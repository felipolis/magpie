/**
 * The page a formatted (HTML) clip is previewed in.
 *
 * The frame is sandboxed without scripts, and this policy blocks every
 * network request, so a copied page can neither run code nor reveal that it
 * was opened (remote images are a common tracking trick).
 */
const POLICY = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:";

/** Design tokens the page uses, resolved from the app's stylesheet. */
export interface DocumentStyle {
  background: string;
  text: string;
  rule: string;
  font: string;
  fontSize: string;
  lineHeight: string;
  padding: string;
  cellPadding: string;
}

/** The tokens a document page reads, by the CSS custom property they come from. */
export const DOCUMENT_TOKENS: Record<keyof DocumentStyle, string> = {
  background: '--color-document-background',
  text: '--color-document-text',
  rule: '--color-document-rule',
  font: '--font-body',
  fontSize: '--text-md',
  lineHeight: '--leading-normal',
  padding: '--space-3',
  cellPadding: '--space-1',
};

/** Resolves the document tokens from the computed style of an element. */
export function documentStyle(computed: CSSStyleDeclaration): DocumentStyle {
  const read = (key: keyof DocumentStyle): string =>
    computed.getPropertyValue(DOCUMENT_TOKENS[key]).trim();
  return {
    background: read('background'),
    text: read('text'),
    rule: read('rule'),
    font: read('font'),
    fontSize: read('fontSize'),
    lineHeight: read('lineHeight'),
    padding: read('padding'),
    cellPadding: read('cellPadding'),
  };
}

export function richTextDocument(html: string, style: DocumentStyle): string {
  return `<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="${POLICY}">
<style>
  html { background: ${style.background}; color: ${style.text}; }
  body {
    margin: 0;
    padding: ${style.padding};
    font-family: ${style.font};
    font-size: ${style.fontSize};
    line-height: ${style.lineHeight};
    overflow-wrap: anywhere;
  }
  img { max-width: 100%; height: auto; }
  table { border-collapse: collapse; }
  td, th { border: 1px solid ${style.rule}; padding: ${style.cellPadding}; }
</style>
</head>
<body>${html}</body>
</html>`;
}
