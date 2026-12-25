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
export interface AppInfo { version: string; worlds_dir: string; log_path: string; world: WorldInfo | null }
export interface WorldFile { file_name: string; path: string }
export interface EditEntry {
  world_day: number; actor: string; role: string; entity: string;
  entity_uid: string; field: string; old_value: string | null; new_value: string | null;
}

export const isTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  listWorlds: () => invoke<WorldFile[]>("list_worlds"),
  createWorld: (name: string, seed: number) => invoke<WorldInfo>("create_world", { name, seed }),
  openWorld: (fileName: string) => invoke<WorldInfo>("open_world", { fileName }),
  closeWorld: () => invoke<void>("close_world"),
  renameWorld: (newName: string, role: string) => invoke<WorldInfo>("rename_world", { newName, role }),
  editLog: () => invoke<EditEntry[]>("edit_log"),
};
