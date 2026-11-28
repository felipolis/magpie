const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
/** Changes this recent read as "now" rather than a count of seconds. */
const JUST_NOW = 45 * SECOND;
/** Past this, a calendar date reads better than a count of days. */
const DATE_AFTER = 7 * DAY;

const LOCALE = 'en';
const relative = new Intl.RelativeTimeFormat(LOCALE, { numeric: 'auto', style: 'short' });
const sameYearDate = new Intl.DateTimeFormat(LOCALE, { month: 'short', day: 'numeric' });
const otherYearDate = new Intl.DateTimeFormat(LOCALE, {
  month: 'short',
  day: 'numeric',
  year: 'numeric',
});

/** How long ago `time` was, as short everyday words: "5 min. ago", "yesterday". */
export function formatRelativeTime(time: number, now: number): string {
  const elapsed = Math.max(0, now - time);
  if (elapsed < JUST_NOW) {
    return 'just now';
  }
  if (elapsed < HOUR) {
    return relative.format(-Math.floor(elapsed / MINUTE), 'minute');
  }
  if (elapsed < DAY) {
    return relative.format(-Math.floor(elapsed / HOUR), 'hour');
  }
  if (elapsed < DATE_AFTER) {
    return relative.format(-Math.floor(elapsed / DAY), 'day');
  }
  const date = new Date(time);
  const format = date.getFullYear() === new Date(now).getFullYear() ? sameYearDate : otherYearDate;
  return format.format(date);
}

/** The full date and time, for tooltips. */
export function formatDateTime(time: number): string {
  return new Intl.DateTimeFormat(LOCALE, { dateStyle: 'medium', timeStyle: 'short' }).format(
    new Date(time),
  );
}
