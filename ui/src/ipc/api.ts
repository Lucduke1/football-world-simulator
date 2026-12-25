// Client typé des commandes Tauri. L'interface n'appelle rien d'autre (§6).
import { invoke } from "@tauri-apps/api/core";

export interface WorldInfo {
  uid: string;
  name: string;
  root_seed: number;
  provenance: "official" | "synthetic" | "sandbox";
  current_day: number;
  current_date: string;
  currency: string;
  engine_version: string;
  schema_version: number;
}
export interface AppInfo { version: string; worlds_dir: string; sandboxes_dir: string; log_path: string; world: WorldInfo | null }
export type Folder = "worlds" | "sandboxes";
export interface WorldFile { file_name: string; folder: Folder; world_name: string | null; provenance: string | null; season: number | null; date: string | null; saved_at: string | null; clubs: string[] }
export type SnapshotKind = "auto" | "restore" | "trash";
export interface Manifest {
  id: string; kind: SnapshotKind; label: string; created_at_utc: string; created_unix: number;
  world_uid: string; world_name: string; world_day: number; world_date: string; provenance: string;
  schema_version: number; engine_version: string; sha256: string; bytes: number;
}
export interface SavesOverview {
  folder: string; restore: Manifest[]; auto: Manifest[]; trash: Manifest[]; trash_days: number; autosaves_kept: number;
}
export interface EditEntry {
  world_day: number; actor: string; role: string; entity: string;
  entity_uid: string; field: string; old_value: string | null; new_value: string | null;
}

export type Entity = "club" | "player" | "stadium" | "staff";
export interface ColumnMapping { entity: Entity; columns: (string | null)[] }
export interface Issue { severity: "error" | "warning"; sheet: string; row: number | null; field: string | null; message: string }
export interface SheetSummary { sheet: string; entity: Entity | null; rows: number; ignored_columns: string[]; empty_counts: Record<string, number> }
export interface Report { file_name: string; sha256: string; sheets: SheetSummary[]; issues: Issue[] }
export interface SheetPreview { name: string; header_row: number; headers: string[]; sample: [number, string[]][]; rows: number; mapping: ColumnMapping | null }
export interface FieldInfo { key: string; label: string; required: boolean }
export interface ImportPreview {
  token: string; file_name: string; sheets: SheetPreview[]; report: Report;
  counts: Record<string, number>; official_problems: string[]; fields: Record<Entity, FieldInfo[]>;
}
export interface Conflict { entity: string; uid: string; field: string; existing: string; incoming: string; overwritten: boolean }
export interface ImportOutcome { batch_id: number; inserted: Record<string, number>; fields_filled: number; conflicts: Conflict[]; restore_point: string | null }
export interface GroupFill { level: number; division_id: string; division_name: string; group: string; size: number; clubs: number; unnamed: number }

export const isTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  listWorlds: () => invoke<WorldFile[]>("list_worlds"),
  createWorld: (name: string, seed: number) => invoke<WorldInfo>("create_world", { name, seed }),
  openWorld: (fileName: string, folder: Folder) => invoke<WorldInfo>("open_world", { fileName, folder }),
  deleteWorld: (fileName: string, folder: Folder) => invoke<string>("delete_world", { fileName, folder }),
  closeWorld: () => invoke<void>("close_world"),
  renameWorld: (newName: string, role: string) => invoke<WorldInfo>("rename_world", { newName, role }),
  editLog: () => invoke<EditEntry[]>("edit_log"),
  savesOverview: () => invoke<SavesOverview>("saves_overview"),
  createRestorePoint: (label: string) => invoke<Manifest>("create_restore_point", { label }),
  verifySnapshot: (kind: SnapshotKind, id: string) => invoke<void>("verify_snapshot", { kind, id }),
  loadSnapshot: (kind: SnapshotKind, id: string) => invoke<WorldInfo>("load_snapshot", { kind, id }),
  createSandbox: (name: string) => invoke<string>("create_sandbox", { name }),
  importPreview: (fileName: string, bytes: number[]) => invoke<ImportPreview>("import_preview", { fileName, bytes }),
  importRemap: (token: string, mappings: (ColumnMapping | null)[]) => invoke<ImportPreview>("import_remap", { token, mappings }),
  importApply: (token: string, overwrite: boolean, role: string) => invoke<ImportOutcome>("import_apply", { token, overwrite, role }),
  createOfficialWorld: (token: string, name: string, seed: number) => invoke<WorldInfo>("create_official_world", { token, name, seed }),
  groupFill: () => invoke<GroupFill[]>("group_fill"),
};
