import { useEffect, useState } from "react";
import { FaRegBell } from "react-icons/fa6";
import { Link } from "react-router-dom";
import { apiClient } from "@lib/api/client";
import { guestUnread, mergeReads } from "@lib/storage/release-reads";
import { useAuth } from "../auth/useAuth";

export function ReleaseNotesBell() {
  const { user, loading } = useAuth();
  const [count, setCount] = useState(0);
  useEffect(() => {
    if (loading) return;
    let version = 0;
    async function refresh() {
      const request = ++version;
      try {
        if (user) await mergeReads();
        const summary = await apiClient.releaseSummary();
        if (version === request) {
          setCount(user ? summary.unreadCount : guestUnread(summary.latestId));
        }
      } catch {
        /* Keep navigation available offline. */
      }
    }
    void refresh();
    window.addEventListener("releases-read", refresh);
    window.addEventListener("focus", refresh);
    window.addEventListener("storage", refresh);
    return () => {
      version++;
      window.removeEventListener("releases-read", refresh);
      window.removeEventListener("focus", refresh);
      window.removeEventListener("storage", refresh);
    };
  }, [user, loading]);
  return (
    <Link
      className="release-bell"
      to="/release-notes"
      aria-label={count ? "Release notes, " + count + " unread" : "Release notes"}
    >
      <FaRegBell aria-hidden />
      {count > 0 && <b>{count > 99 ? "99+" : count}</b>}
    </Link>
  );
}
