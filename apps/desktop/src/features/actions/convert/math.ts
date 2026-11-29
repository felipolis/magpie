/**
 * Arithmetic, evaluated by a small parser: copied text is never run as code.
 *
 * It reads `+ - * / × ÷ ^ %` and parentheses, and accepts a comma as the
 * decimal separator when the number has no dot, as people write in Brazil.
 * Percentages work as on a calculator: `100 - 15%` is 85.
 */

const PERCENT = 100;
const MAX_FRACTION_DIGITS = 10;

type Token =
  { type: 'number'; value: number; percent: boolean } | { type: 'operator'; value: string };

function tokenize(text: string): Token[] | null {
  const tokens: Token[] = [];
  const pattern = /\s*(?:(\d[\d.,]*)(%?)|([-+*/×÷^()]))/y;
  let index = 0;
  const source = text.trim();
  while (index < source.length) {
    pattern.lastIndex = index;
    const match = pattern.exec(source);
    if (!match) {
      return null;
    }
    index = pattern.lastIndex;
    if (match[1] !== undefined) {
      const value = parseNumber(match[1]);
      if (Number.isNaN(value)) {
        return null;
      }
      tokens.push({ type: 'number', value, percent: match[2] === '%' });
    } else if (match[3] !== undefined) {
      tokens.push({
        type: 'operator',
        value: match[3] === '×' ? '*' : match[3] === '÷' ? '/' : match[3],
      });
    }
  }
  return tokens;
}

/** `3,5` is 3.5; `1,000.5` is 1000.5. */
function parseNumber(text: string): number {
  const normalized = text.includes('.') ? text.replaceAll(',', '') : text.replace(',', '.');
  return /^\d+(\.\d+)?$/.test(normalized) ? Number(normalized) : Number.NaN;
}

/** Recursive descent over the tokens, from the loosest operators down. */
class Parser {
  #index = 0;

  constructor(private readonly tokens: Token[]) {}

  parse(): number | null {
    const value = this.#sum();
    return value !== null && this.#index === this.tokens.length ? value : null;
  }

  #peek(): Token | undefined {
    return this.tokens[this.#index];
  }

  #takeOperator(...operators: string[]): string | null {
    const token = this.#peek();
    if (token?.type === 'operator' && operators.includes(token.value)) {
      this.#index += 1;
      return token.value;
    }
    return null;
  }

  #sum(): number | null {
    let left = this.#product();
    let operator: string | null;
    while (left !== null && (operator = this.#takeOperator('+', '-')) !== null) {
      const next = this.#peek();
      const percent = next?.type === 'number' && next.percent;
      const right = this.#product();
      if (right === null) {
        return null;
      }
      // On a calculator, "a + b%" adds b percent of a; b% already reads as b/100.
      const amount = percent ? left * right : right;
      left = operator === '+' ? left + amount : left - amount;
    }
    return left;
  }

  #product(): number | null {
    let left = this.#power();
    let operator: string | null;
    while (left !== null && (operator = this.#takeOperator('*', '/')) !== null) {
      const right = this.#power();
      if (right === null || (operator === '/' && right === 0)) {
        return null;
      }
      left = operator === '*' ? left * right : left / right;
    }
    return left;
  }

  #power(): number | null {
    const base = this.#unary();
    if (base !== null && this.#takeOperator('^') !== null) {
      const exponent = this.#power();
      return exponent === null ? null : base ** exponent;
    }
    return base;
  }

  #unary(): number | null {
    if (this.#takeOperator('-') !== null) {
      const value = this.#unary();
      return value === null ? null : -value;
    }
    this.#takeOperator('+');
    return this.#primary();
  }

  #primary(): number | null {
    if (this.#takeOperator('(') !== null) {
      const value = this.#sum();
      return this.#takeOperator(')') === null ? null : value;
    }
    const token = this.#peek();
    if (token?.type !== 'number') {
      return null;
    }
    this.#index += 1;
    return token.percent ? token.value / PERCENT : token.value;
  }
}

/** The value of an expression, or `null` when it is not valid arithmetic. */
export function evaluate(expression: string): number | null {
  const tokens = tokenize(expression);
  if (!tokens || tokens.length === 0) {
    return null;
  }
  const value = new Parser(tokens).parse();
  return value !== null && Number.isFinite(value) ? value : null;
}

/**
 * A result written plainly, without floating-point noise, with the decimal
 * separator the expression used: `3,5 * 2` gives `7`, `1,5 + 1` gives `2,5`.
 */
export function formatResult(value: number, expression: string): string {
  const plain = String(Number(value.toFixed(MAX_FRACTION_DIGITS)));
  return writesDecimalComma(expression) ? plain.replace('.', ',') : plain;
}

/** Whether decimals are written with a comma, read the way `parseNumber` reads them. */
function writesDecimalComma(expression: string): boolean {
  return /\d,\d/.test(expression) && !/\d\.\d/.test(expression);
}
