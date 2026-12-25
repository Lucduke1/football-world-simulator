import { createContext, useContext } from "react";
import type { SimStatus } from "../../ipc/sim";
import type { Role } from "../../i18n/fr";

export interface Ctx {
  status: SimStatus | null;
  role: Role;
  tick: number;
  go: (page: string, param?: string) => void;
  refresh: () => Promise<void>;
}
export const GameCtx = createContext<Ctx>({ status: null, role: "observer", tick: 0, go: () => {}, refresh: async () => {} });
export const useGame = () => useContext(GameCtx);
