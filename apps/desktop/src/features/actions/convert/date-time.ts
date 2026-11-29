/** Dates, times and Unix timestamps, read and written in the usual formats. */

const MILLIS_PER_SECOND = 1000;
const UNIX_MILLIS_DIGITS = 13;

/** Reads an ISO date, a day-first date (`28/11/2026 14:30`) or a Unix timestamp. */
export function parseDateTime(text: string): Date | null {
  const value = text.trim();
  if (/^\d{10}(\d{3})?$/.test(value)) {
    const number = Number(value);
    return new Date(value.length === UNIX_MILLIS_DIGITS ? number : number * MILLIS_PER_SECOND);
  }
  const dayFirst = /^(\d{2})\/(\d{2})\/(\d{4})(?: (\d{2}):(\d{2})(?::(\d{2}))?)?$/.exec(value);
  if (dayFirst) {
    const [, day, month, year, hours = '0', minutes = '0', seconds = '0'] = dayFirst;
    return new Date(
      Number(year),
      Number(month) - 1,
      Number(day),
      Number(hours),
      Number(minutes),
      Number(seconds),
    );
  }
  // A date without a time means that day in the local time zone, not UTC.
  const isoDate = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (isoDate) {
    const [, year, month, day] = isoDate;
    return new Date(Number(year), Number(month) - 1, Number(day));
  }
  const parsed = new Date(value);
  return Number.isNaN(parsed.getTime()) ? null : parsed;
}

export function toUnixSeconds(date: Date): string {
  return String(Math.floor(date.getTime() / MILLIS_PER_SECOND));
}

export function toIso(date: Date): string {
  return date.toISOString();
}

/** The date and time as people read them where the computer is. */
export function toLocal(date: Date): string {
  return new Intl.DateTimeFormat(undefined, { dateStyle: 'full', timeStyle: 'medium' }).format(
    date,
  );
}

export function toUtc(date: Date): string {
  return new Intl.DateTimeFormat(undefined, {
    dateStyle: 'medium',
    timeStyle: 'medium',
    timeZone: 'UTC',
  }).format(date);
}
