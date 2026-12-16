import { apiClient } from "../api/client";
import { z } from "zod";
const key = "aaidle.release-reads.v1";
const schema = z.object({ through: z.int().nonnegative(), ids: z.array(z.int().positive()) });
let memory = { through: 0, ids: [] as number[] };
export function guestReads() {
  try {
    const raw = localStorage.getItem(key);
    return raw ? schema.parse(JSON.parse(raw)) : memory;
  } catch {
    return memory;
  }
}
export function guestUnread(latest: number) {
  const { through, ids } = guestReads();
  return Math.max(0, latest - through - ids.filter((id) => id > through && id <= latest).length);
}
export function saveReads(body: { eventIds: number[] } | { throughId: number }) {
  const { through, ids } = guestReads();
  const limit = "throughId" in body ? Math.max(through, body.throughId) : through;
  memory = {
    through: limit,
    ids: [...new Set([...ids, ...("eventIds" in body ? body.eventIds : [])])].filter(
      (id) => id > limit,
    ),
  };
  try {
    localStorage.setItem(key, JSON.stringify(memory));
  } catch {
    /* Session-only fallback */
  }
}
export async function mergeReads() {
  const { through, ids } = guestReads();
  if (through) await apiClient.readReleases({ throughId: through });
  for (let i = 0; i < ids.length; i += 500) {
    await apiClient.readReleases({ eventIds: ids.slice(i, i + 500) });
  }
  if (through || ids.length) {
    memory = { through: 0, ids: [] };
    try {
      localStorage.removeItem(key);
    } catch {
      /* Idempotent retry */
    }
    window.dispatchEvent(new Event("releases-merged"));
  }
}
