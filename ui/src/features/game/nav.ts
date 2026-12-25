import { createContext, useContext } from "react";
import type { Mandate, SimStatus } from "../../ipc/sim";
import type { Role } from "../../i18n/fr";

export interface Ctx {
  status: SimStatus | null;
  role: Role;
  tick: number;
  go: (page: string, param?: string) => void;
  openDeal: (id: number) => void;
  unread: number;
  refresh: () => Promise<void>;
  activeClub: string | null;
  setActiveClub: (uid: string) => void;
  activePlayer: { uid: string; name: string; club_uid: string | null } | null;
  setActivePlayer: (p: { uid: string; name: string; club_uid: string | null } | null) => void;
  /** Responsabilité active (club, sélection ou organisation) ; null en observateur ou joueur. */
  mandate: Mandate | null;
  setMandate: (id: number) => void;
  openPlayer: (uid: string) => void;
}
export const GameCtx = createContext<Ctx>({ status: null, role: "observer", tick: 0, go: () => {}, openDeal: () => {}, unread: 0, refresh: async () => {}, activeClub: null, setActiveClub: () => {}, activePlayer: null, setActivePlayer: () => {}, mandate: null, setMandate: () => {}, openPlayer: () => {} });
export const useGame = () => useContext(GameCtx);
