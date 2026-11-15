import { fish, type FishRecord } from './data';
import { fill, fishName, t, type Lang } from './i18n';

export interface Finding {
  text: string;
}

export function computeStats(records: FishRecord[] = fish) {
  const rated = records.filter((f) => f.score.status === 'RATED');
  const capped = records.filter((f) => f.score.status === 'RATED' && f.score.grade !== f.score.nutrition_grade);
  return {
    total: records.length,
    rated: rated.length,
    notRated: records.length - rated.length,
    gradeA: records.filter((f) => f.score.grade === 'A').length,
    capped,
    hgUnknown: records.filter((f) => f.score.status === 'RATED' && f.score.hg_tier === 'UNKNOWN').length,
    omega: records.filter((f) => (f.per_100g.epa_dha_mg ?? 0) >= 1750).length,
  };
}

export function findings(lang: Lang): string[] {
  const d = t(lang).findings;
  const s = computeStats();
  return [
    fill(d.rated, { rated: s.rated, total: s.total, notRated: s.notRated }),
    fill(d.gradeA, { n: s.gradeA }),
    fill(d.omega, { n: s.omega }),
    fill(d.capped, { n: s.capped.length, names: s.capped.map((f) => fishName(f, lang)).join(', ') }),
    fill(d.hgUnknown, { n: s.hgUnknown }),
  ];
}
