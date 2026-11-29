/** JSON: pretty-printing, compacting and pointing at the error in broken JSON. */

const INDENT = 2;

export function formatJson(text: string): string {
  return JSON.stringify(JSON.parse(text), null, INDENT);
}

export function minifyJson(text: string): string {
  return JSON.stringify(JSON.parse(text));
}

/** Where JSON stops being valid, for the preview to point at. */
export interface JsonProblem {
  message: string;
  /** 1-based line of the error, when the parser reports a position. */
  line: number | null;
}

/** Why the text is not valid JSON, or `null` when it is. */
export function jsonProblem(text: string): JsonProblem | null {
  try {
    JSON.parse(text);
    return null;
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    const position = /position (\d+)/.exec(message)?.[1];
    const line = position === undefined ? null : text.slice(0, Number(position)).split('\n').length;
    return { message, line };
  }
}
