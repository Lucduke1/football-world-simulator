import { invoke } from "@tauri-apps/api/core";

export interface Mandate { id: number; role: string; role_name: string; entity: string; kind: "club" | "nation" | "org"; since: string; name: string; detail: string; balance: number | null; next: string | null; unread: number }
export interface MoveView { club_uid: string; club: string; from: string; to: string; reason: string; up: boolean; licence: boolean; alternatives: [string, string][] }
export interface Investigation { id: number; club_uid: string; club: string; subject: string; opened: string; closed: string | null; outcome: string | null }
export interface Pending { kind: string; title: string; role: string; day: number }
export interface SimStatus { started: boolean; date: string; season: number; pending: Pending[]; notes: string[]; controlled: [string, string][]; mandates: Mandate[]; divisions: [string, string, string[]][] }
export interface AdvanceReport { days: number; matches: number; stopped: string; date: string }
export interface ClubRow { uid: string; name: string; division: string; division_id: string; group: string; city: string; reputation: number; balance: string; balance_cents: number; controlled: boolean; generated: boolean; squad: number; avg_gen: number }
export interface StandingOut { pos: number; club: ClubRow; played: number; won: number; drawn: number; lost: number; gf: number; ga: number; points: number }
export interface FixtureOut { season: number; id: number; date: string; day: number; competition: string; home: string; away: string; home_uid: string; away_uid: string; score: string | null }
export interface PlayerOut {
  uid: string; name: string; age: number; nationality: string; pos: string; profile: string; alt: string[]; gen: number; potential: number; attrs: number[]; club: string | null; club_uid: string | null;
  value: string; wage: string; contract_end: number; form: number; morale: number; fatigue: number; injured: boolean; suspended: number; apps: number; goals: number; assists: number;
  rating: number; career_apps: number; career_goals: number; generated: boolean; edited: boolean; retired: boolean;
}
export interface Page<T> { total: number; items: T[] }
export interface LedgerRow { day: number; date: string; amount: number; kind: string; label: string }
export interface ClubDetail { club: ClubRow; stadium: string; capacity: number; colors: string; coach: string; coach_quality: number; points_penalty: number; formation: string; squad: PlayerOut[]; ledger: LedgerRow[]; totals: [string, string][] }
export interface MatchEvent { minute: number; kind: string; home_side: boolean; player: number | null; other: number | null; x: number; y: number }
export interface MatchResult { hg: number; ag: number; pens: [number, number] | null; extra_time: boolean; attendance: number; weather: string; events: MatchEvent[]; lineups?: [number, number, number][][]; stats: { possession_home: number; shots: [number, number]; on_target: [number, number]; corners: [number, number]; fouls: [number, number]; offsides: [number, number]; saves: [number, number] } }
export interface MatchDetail { fixture: FixtureOut; result: MatchResult; names: Record<string, string>; uids: Record<string, string> }
export interface NewsRow { day: number; date: string; category: string; title: string; body: string }
export interface TransferRow { day: number; date: string; player: string; player_uid: string; from_uid: string | null; to_uid: string; fee: number; kind: string }

export const sim = {
  status: () => invoke<SimStatus>("sim_status"),
  start: (kings: boolean) => invoke<void>("sim_start", { kings }),
  advance: (days: number, clubUid: string | null = null) => invoke<AdvanceReport>("sim_advance", { days, clubUid }),
  cancel: () => invoke<void>("sim_cancel"),
  standings: (division: string, group: string) => invoke<StandingOut[]>("standings", { division, group }),
  fixtures: (fromDay: number, toDay: number, clubUid: string | null, limit: number, playoffs = false) => invoke<FixtureOut[]>("fixtures", { fromDay, toDay, clubUid, limit, playoffs }),
  match: (season: number, id: number) => invoke<MatchDetail>("match_detail", { season, id }),
  players: (query: string, pos: string | null, sort: string, offset: number, limit: number, freeOnly: boolean) => invoke<Page<PlayerOut>>("players_search", { query, pos, sort, offset, limit, freeOnly }),
  clubs: (query: string) => invoke<ClubRow[]>("clubs_list", { query }),
  club: (uid: string) => invoke<ClubDetail>("club_detail", { uid }),
  offer: (playerUid: string, clubUid: string, feeEuros: number) => invoke<string>("transfer_offer", { playerUid, clubUid, feeEuros }),
  loan: (playerUid: string, clubUid: string) => invoke<void>("transfer_loan", { playerUid, clubUid }),
  setFormation: (clubUid: string, formation: string) => invoke<void>("set_formation", { clubUid, formation }),
  renew: (playerUid: string, years: number, wageEuros: number) => invoke<string>("contract_renew", { playerUid, years, wageEuros }),
  release: (playerUid: string) => invoke<string>("contract_release", { playerUid }),
  records: () => invoke<{ scorers: [string, string, number, number, boolean, string | null][]; hall_of_fame: [string, string, number, number, string | null][] }>("records"),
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
  financeState: (club_uid: string) => invoke<any>("finance_state", { clubUid: club_uid }),
  lineupState: (club_uid: string) => invoke<any>("lineup_state", { clubUid: club_uid }),
  lineupAuto: (club_uid: string, formation: string) => invoke<any>("lineup_auto", { clubUid: club_uid, formation }),
  lineupSave: (role: string, club_uid: string, lineup: any) => invoke<string>("lineup_save", { role, clubUid: club_uid, lineup }),
  lineupActivate: (club_uid: string, name: string) => invoke<void>("lineup_activate", { clubUid: club_uid, name }),
  lineupDelete: (club_uid: string, name: string) => invoke<void>("lineup_delete", { clubUid: club_uid, name }),
  marketSearch: (club_uid: string, filter: any) => invoke<any>("market_search", { clubUid: club_uid, filter }),
  squadMarket: (club_uid: string) => invoke<any[]>("squad_market", { clubUid: club_uid }),
  dealOpen: (role: string, club_uid: string, player_uid: string) => invoke<number>("deal_open", { role, clubUid: club_uid, playerUid: player_uid }),
  dealState: (id: number) => invoke<any>("deal_state", { id }),
  dealsList: (club_uid: string) => invoke<any>("deals_list", { clubUid: club_uid }),
  dealOffer: (role: string, id: number, fee_eur: number, bonus_eur: number, sell_on: number, swap_uid: string | null) => invoke<string>("deal_offer", { role, id, feeEur: fee_eur, bonusEur: bonus_eur, sellOn: sell_on, swapUid: swap_uid }),
  dealContract: (role: string, id: number, wage_eur: number, years: number, signing_eur: number, perf_eur: number) => invoke<string>("deal_contract", { role, id, wageEur: wage_eur, years, signingEur: signing_eur, perfEur: perf_eur }),
  dealCancel: (role: string, id: number) => invoke<void>("deal_cancel", { role, id }),
  dealSell: (role: string, id: number, action: string, counter_eur: number) => invoke<string>("deal_sell", { role, id, action, counterEur: counter_eur }),
  listPlayer: (role: string, player_uid: string, asking_eur: number, listed: boolean) => invoke<string>("list_player", { role, playerUid: player_uid, askingEur: asking_eur, listed }),
  loanIn: (role: string, club_uid: string, player_uid: string) => invoke<string>("loan_in", { role, clubUid: club_uid, playerUid: player_uid }),
  mailList: (role: string, club_uid: string | null) => invoke<any>("mail_list", { role, clubUid: club_uid }),
  mailUnread: (role: string, clubUid: string | null) => invoke<number>("mail_unread", { role, clubUid }),
  mandates: () => invoke<{ mandates: Mandate[]; nations: [string, string][] }>("mandates_state"),
  mandateAdd: (role: string, entity: string) => invoke<string>("mandate_add", { role, entity }),
  mandateRemove: (id: number) => invoke<string>("mandate_remove", { id }),
  mandatesSet: (list: [string, string][]) => invoke<void>("mandates_set", { list }),
  cases: (id: number | null) => invoke<any>("cases_state", { id }),
  caseOpen: (clubUid: string, subject: string) => invoke<number>("case_open", { clubUid, subject }),
  caseRead: (id: number, piece: number) => invoke<void>("case_read", { id, piece }),
  caseAction: (id: number, action: string) => invoke<string>("case_action", { id, action }),
  caseDecide: (id: number, f: any) => invoke<string>("case_decide", { id, decision: f.decision, motive: f.motive, points: f.points, fineEur: f.fine, banDays: f.ban, licence: f.licence }),
  debts: (clubUid: string) => invoke<any>("debts_state", { clubUid }),
  debtRepay: (clubUid: string, id: number, euros: number) => invoke<string>("debt_repay", { clubUid, id, euros }),
  debtPlan: (clubUid: string, id: number, season: number, percent: number) => invoke<string>("debt_plan", { clubUid, id, season, percent }),
  coachState: (clubUid: string) => invoke<any>("coach_state", { clubUid }),
  coachFire: (clubUid: string) => invoke<string>("coach_fire", { clubUid }),
  coachHire: (clubUid: string, name: string) => invoke<string>("coach_hire", { clubUid, name }),
  listLoan: (playerUid: string, on: boolean) => invoke<string>("list_loan", { playerUid, on }),
  cup: () => invoke<any>("cup_state"),
  intl: () => invoke<any>("intl_state"),
  selection: (uid: string) => invoke<any>("selection_state", { uid }),
  selectionCall: (uid: string, playerUid: string, on: boolean) => invoke<string>("selection_call", { uid, playerUid, on }),
  selectionAuto: (uid: string) => invoke<string>("selection_auto", { uid }),
  profile: (uid: string) => invoke<any>("player_profile", { uid }),
  clubHonours: (uid: string) => invoke<any>("club_honours", { uid }),
  mailRead: (id: number) => invoke<void>("mail_read", { id }),
  mailStar: (id: number) => invoke<void>("mail_star", { id }),
  mailAction: (role: string, id: number, kind: string, arg: string) => invoke<string>("mail_action", { role, id, kind, arg }),
  awardsState: () => invoke<any>("awards_state"),
  awardChoose: (role: string, key: string, index: number) => invoke<string>("award_choose", { role, key, index }),
  awardsOf: (kind: string, uid: string) => invoke<any[]>("awards_of", { kind, uid }),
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
