import { describe, expect, it } from 'vitest';

import {
  DOCUMENT_TOKENS,
  type DocumentStyle,
  documentStyle,
  richTextDocument,
} from './rich-text-document';

const STYLE: DocumentStyle = {
  background: '#fff',
  text: '#111',
  rule: '#ddd',
  font: 'sans-serif',
  fontSize: '13px',
  lineHeight: '1.5',
  padding: '12px',
  cellPadding: '4px',
};

describe('richTextDocument', () => {
  it('forbids scripts and every network request', () => {
    const page = richTextDocument('<p>hi</p>', STYLE);
    expect(page).toContain("default-src 'none'");
    expect(page).toContain('img-src data:');
    expect(page).not.toContain('script-src');
  });

  it('places the copied HTML in the body with the given style', () => {
    const page = richTextDocument('<b>bold</b>', STYLE);
    expect(page).toContain('<body><b>bold</b></body>');
    expect(page).toContain('background: #fff');
    expect(page).toContain('font-size: 13px');
  });
});

describe('documentStyle', () => {
  it('reads every token from the computed style', () => {
    const element = document.createElement('div');
    for (const [key, property] of Object.entries(DOCUMENT_TOKENS)) {
      element.style.setProperty(property, `value-of-${key}`);
    }

    const style = documentStyle(element.style);

    expect(style.background).toBe('value-of-background');
    expect(style.cellPadding).toBe('value-of-cellPadding');
  });
});
