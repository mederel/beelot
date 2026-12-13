// The progress chart of the costly cards (US-243): the server sends the weeks that have analysed rounds, the chart
// shows their rate (costly cards per round) with the best rate lowest.

export interface MistakeWeek {
  /** The Monday of the week, YYYY-MM-DD in UTC. */
  week: string;
  rounds: number;
  costly: number;
  pointsLost: number;
}

export interface MistakeKind {
  reason: string;
  count: number;
}

export interface TrendPoint {
  x: number;
  y: number;
  week: string;
  rate: number;
}

// A chart of fewer weeks shows nothing a list does not.
const MIN_WEEKS = 3;
const MARGIN = 3;
const DAY = 24 * 60 * 60 * 1000;

export const showChart = (weeks: MistakeWeek[]): boolean => weeks.length >= MIN_WEEKS;

const weekIndex = (week: string): number => Math.round(Date.parse(`${week}T00:00:00Z`) / (7 * DAY));

// The points in a width x height box: the oldest week on the left, a week with no round has no point and leaves a gap,
// the rate 0 on the bottom line and the highest rate at the top.
export function trendPoints(weeks: MistakeWeek[], width: number, height: number): TrendPoint[] {
  const counted = weeks.filter((week) => week.rounds > 0);
  if (counted.length === 0) return [];
  const first = weekIndex(counted[0].week);
  const span = weekIndex(counted[counted.length - 1].week) - first;
  const highest = Math.max(...counted.map((week) => week.costly / week.rounds)) || 1;
  return counted.map((week) => {
    const rate = week.costly / week.rounds;
    const x = span === 0 ? width / 2 : ((weekIndex(week.week) - first) * width) / span;
    const y = MARGIN + (1 - rate / highest) * (height - 2 * MARGIN);
    return { x, y, week: week.week, rate };
  });
}

export const kindRows = (kinds: MistakeKind[] | undefined): MistakeKind[] => (kinds ?? []).map(({ reason, count }) => ({ reason, count }));
