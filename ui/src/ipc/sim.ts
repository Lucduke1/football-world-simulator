import { invoke } from "@tauri-apps/api/core";

export const FORMATIONS = ["4-4-2", "4-3-3", "4-2-3-1", "3-5-2", "5-3-2", "4-5-1"];
export interface MoveView { club_uid: string; club: string; from: string; to: string; reason: string; up: boolean; licence: boolean; alternatives: [string, string][] }
export interface Investigation { id: number; club_uid: string; club: string; subject: string; opened: string; closed: string | null; outcome: string | null }
export interface Pending { kind: string; title: string; role: string; day: number }
export interface SimStatus { started: boolean; date: string; season: number; pending: Pending[]; notes: string[]; controlled: [string, string][]; divisions: [string, string, string[]][] }
export interface AdvanceReport { days: number; matches: number; stopped: string; date: string }
export interface ClubRow { uid: string; name: string; division: string; division_id: string; group: string; city: string; reputation: number; balance: string; balance_cents: number; controlled: boolean; generated: boolean; squad: number; avg_gen: number }
export interface StandingOut { pos: number; club: ClubRow; played: number; won: number; drawn: number; lost: number; gf: number; ga: number; points: number }
export interface FixtureOut { season: number; id: number; date: string; day: number; competition: string; home: string; away: string; home_uid: string; away_uid: string; score: string | null }
export interface PlayerOut {
  uid: string; name: string; age: number; nationality: string; pos: string; gen: number; potential: number; attrs: number[]; club: string | null; club_uid: string | null;
  value: string; wage: string; contract_end: number; form: number; morale: number; fatigue: number; injured: boolean; suspended: number; apps: number; goals: number; assists: number;
  rating: number; career_apps: number; career_goals: number; generated: boolean; edited: boolean; retired: boolean;
}
export interface Page<T> { total: number; items: T[] }
export interface LedgerRow { day: number; date: string; amount: number; kind: string; label: string }
export interface ClubDetail { club: ClubRow; stadium: string; capacity: number; colors: string; coach: string; coach_quality: number; points_penalty: number; formation: string; squad: PlayerOut[]; ledger: LedgerRow[]; totals: [string, string][] }
export interface MatchEvent { minute: number; kind: string; home_side: boolean; player: number | null; other: number | null; x: number; y: number }
export interface MatchResult { hg: number; ag: number; pens: [number, number] | null; extra_time: boolean; attendance: number; weather: string; events: MatchEvent[]; stats: { possession_home: number; shots: [number, number]; on_target: [number, number]; corners: [number, number]; fouls: [number, number]; offsides: [number, number]; saves: [number, number] } }
export interface MatchDetail { fixture: FixtureOut; result: MatchResult; names: Record<string, string> }
export interface NewsRow { day: number; date: string; category: string; title: string; body: string }
export interface TransferRow { day: number; date: string; player: string; from_uid: string | null; to_uid: string; fee: number; kind: string }

export const sim = {
  status: () => invoke<SimStatus>("sim_status"),
  start: () => invoke<void>("sim_start"),
  advance: (days: number, clubUid: string | null = null) => invoke<AdvanceReport>("sim_advance", { days, clubUid }),
  cancel: () => invoke<void>("sim_cancel"),
  standings: (division: string, group: string) => invoke<StandingOut[]>("standings", { division, group }),
  fixtures: (fromDay: number, toDay: number, clubUid: string | null, limit: number) => invoke<FixtureOut[]>("fixtures", { fromDay, toDay, clubUid, limit }),
  match: (season: number, id: number) => invoke<MatchDetail>("match_detail", { season, id }),
  players: (query: string, pos: string | null, sort: string, offset: number, limit: number, freeOnly: boolean) => invoke<Page<PlayerOut>>("players_search", { query, pos, sort, offset, limit, freeOnly }),
  clubs: (query: string) => invoke<ClubRow[]>("clubs_list", { query }),
  club: (uid: string) => invoke<ClubDetail>("club_detail", { uid }),
  offer: (playerUid: string, clubUid: string, feeEuros: number) => invoke<string>("transfer_offer", { playerUid, clubUid, feeEuros }),
  loan: (playerUid: string, clubUid: string) => invoke<void>("transfer_loan", { playerUid, clubUid }),
  setFormation: (clubUid: string, formation: string) => invoke<void>("set_formation", { clubUid, formation }),
  renew: (playerUid: string, years: number, wageEuros: number) => invoke<string>("contract_renew", { playerUid, years, wageEuros }),
  release: (playerUid: string) => invoke<string>("contract_release", { playerUid }),
  records: () => invoke<{ scorers: [string, string, number, number, boolean][]; hall_of_fame: [string, string, number, number][] }>("records"),
  inject: (clubUid: string, euros: number) => invoke<void>("owner_inject", { clubUid, euros }),
  mfaValidate: (role: string, swaps: [string, string][] = []) => invoke<void>("mfa_validate", { role, swaps }),
  movements: () => invoke<MoveView[]>("mfa_movements"),
  projection: () => invoke<[string, string][]>("projection"),
  setControl: (clubUid: string, on: boolean) => invoke<void>("set_control", { clubUid, on }),
  licence: (role: string, clubUid: string, ok: boolean, reason: string) => invoke<void>("mfa_licence", { role, clubUid, ok, reason }),
  postpone: (role: string, fixtureId: number, day: number) => invoke<string>("mfa_postpone", { role, fixtureId, day }),
  merge: (role: string, a: string, b: string, name: string) => invoke<string>("mfa_merge", { role, a, b, name }),
  createClub: (role: string, slot: string, name: string, city: string, stadium: string, colors: string) => invoke<string>("mfa_create", { role, slot, name, city, stadium, colors }),
  quota: (role: string, division: string, n: number) => invoke<void>("mfa_quota", { role, division, n }),
  investigate: (role: string, clubUid: string, subject: string) => invoke<number>("mfa_investigate", { role, clubUid, subject }),
  closeCase: (role: string, id: number, outcome: string, points: number, fineEuros: number, banDays: number) => invoke<void>("mfa_close", { role, id, outcome, points, fineEuros, banDays }),
  euroState: () => invoke<any>("euro_state"),
  academyState: (club_uid: string) => invoke<any>("academy_state", { clubUid: club_uid }),
  academyPromote: (player_uid: string) => invoke<string>("academy_promote", { playerUid: player_uid }),
  academyInvest: (club_uid: string, euros: number) => invoke<string>("academy_invest", { clubUid: club_uid, euros }),
  mfaState: () => invoke<{ investigations: Investigation[]; quotas: [string, number][]; no_licence: [string, string][] }>("mfa_state"),
  mfaSanction: (role: string, clubUid: string, points: number, fineEuros: number, banDays: number, reason: string) => invoke<void>("mfa_sanction", { role, clubUid, points, fineEuros, banDays, reason }),
  eflEdit: (role: string, uid: string, attrs: number[], potential: number) => invoke<PlayerOut>("efl_edit_player", { role, uid, attrs, potential }),
  news: (offset: number, limit: number, category: string | null) => invoke<NewsRow[]>("news_list", { offset, limit, category }),
  transfers: (limit: number) => invoke<[TransferRow, string, string, string][]>("transfers_list", { limit }),
  archives: () => invoke<any[]>("archives_list"),
  exportJson: (what: string) => invoke<string>("export_json", { what }),
};

export const ATTR_LABELS = ["Vitesse", "Tir", "Passes", "Dribbles", "Défense", "Physique"];
