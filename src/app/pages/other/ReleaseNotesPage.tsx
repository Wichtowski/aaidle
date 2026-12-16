import { useEffect, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { SiteNavbar } from "@components/ui/SiteNavbar";
import { useAuth } from "@components/auth/useAuth";
import { apiClient } from "@lib/api/client";
import { guestReads, saveReads } from "@lib/storage/release-reads";
import { focusedClassicCategories } from "@lib/domain/models/model-types";
import { describe, categoryLabel } from "@lib/domain/releases";
import type { ReleaseEvent } from "@lib/validation/releases";

export default function ReleaseNotesPage() {
  const [params] = useSearchParams();
  const category = focusedClassicCategories.find((c) => c === params.get("category")) ?? "";
  const { loading, user } = useAuth();
  return (
    <main className="page">
      <SiteNavbar />
      <section className="release-list">
        <h1>Release notes</h1>
        <nav aria-label="Catalog category">
          {["", ...focusedClassicCategories].map((c) => (
            <Link
              key={c}
              aria-current={category === c ? "page" : undefined}
              to={c ? "?category=" + c : "/release-notes"}
            >
              {c ? categoryLabel(c as (typeof focusedClassicCategories)[number]) : "All"}
            </Link>
          ))}
        </nav>
        {!loading && (
          <History key={category + ":" + user?.id} category={category} signedIn={!!user} />
        )}
      </section>
    </main>
  );
}

function History({ category, signedIn }: { category: string; signedIn: boolean }) {
  const [events, setEvents] = useState<ReleaseEvent[]>([]);
  const [latest, setLatest] = useState(0);
  const [cursor, setCursor] = useState<number | null>(null);
  const [next, setNext] = useState<number | null>(null);
  const [revision, reload] = useState(0);
  const [busy, setBusy] = useState(true);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    const refresh = () => {
      setCursor(null);
      reload((n) => n + 1);
    };
    window.addEventListener("releases-merged", refresh);
    return () => window.removeEventListener("releases-merged", refresh);
  }, []);
  useEffect(() => {
    let alive = true;
    void apiClient
      .releases(category, cursor)
      .then((page) => {
        if (!alive) return;
        const { through, ids } = guestReads();
        const rows = page.events.map((e) => ({
          ...e,
          isRead: signedIn ? e.isRead : e.id <= through || ids.includes(e.id),
        }));
        setEvents((old) => (cursor ? [...old, ...rows] : rows));
        if (!cursor) setLatest(page.latestId);
        setNext(page.nextCursor);
        setFailed(false);
      })
      .catch(() => {
        if (alive) setFailed(true);
      })
      .finally(() => {
        if (alive) setBusy(false);
      });
    return () => {
      alive = false;
    };
  }, [category, cursor, signedIn, revision]);

  async function mark(ids: number[] | null) {
    const body = ids ? { eventIds: ids } : { throughId: latest };
    try {
      if (signedIn) await apiClient.readReleases(body);
      else saveReads(body);
      setEvents((old) =>
        old.map((e) => ((ids ? ids.includes(e.id) : e.id <= latest) ? { ...e, isRead: true } : e)),
      );
      window.dispatchEvent(new Event("releases-read"));
    } catch {
      setFailed(true);
    }
  }
  useEffect(() => {
    if (failed || typeof IntersectionObserver === "undefined") return;
    const observer = new IntersectionObserver((entries) => {
      const ids = entries
        .filter((entry) => entry.isIntersecting)
        .map((entry) => Number(entry.target.getAttribute("data-unread")));
      if (ids.length) void mark(ids);
    });
    document
      .querySelectorAll(".release-list [data-unread]")
      .forEach((node) => observer.observe(node));
    return () => observer.disconnect();
  }, [events, failed, signedIn, latest]);
  const groups = new Map<string, ReleaseEvent[]>();
  for (const e of events) {
    const key = e.runId + ":" + e.modelId;
    const group = groups.get(key) ?? [];
    group.push(e);
    groups.set(key, group);
  }
  let day = "";
  return (
    <>
      {latest > 0 && (
        <button type="button" onClick={() => void mark(null)}>
          Mark all as read
        </button>
      )}
      {Array.from(groups, ([key, rows]) => {
        const first = rows[0];
        const date = new Date(first.occurredAt).toLocaleDateString(undefined, {
          dateStyle: "long",
        });
        const heading = day !== date;
        day = date;
        return (
          <div key={key}>
            {heading && <h2>{date}</h2>}
            <article>
              <small>
                {first.categories.map(categoryLabel).join(" · ")} · {first.changeType}
              </small>
              <h3>{first.modelName}</h3>
              {rows.map((e) => (
                <p key={e.id} data-unread={e.isRead ? undefined : e.id}>
                  {describe(e)}
                </p>
              ))}
            </article>
          </div>
        );
      })}
      {failed ? (
        <p role="alert">
          Could not sync release notes.{" "}
          <button
            onClick={() => {
              setCursor(null);
              reload((n) => n + 1);
            }}
          >
            Retry
          </button>
        </p>
      ) : busy ? (
        <p role="status">Loading changes…</p>
      ) : !events.length ? (
        <p>No catalog changes yet.</p>
      ) : (
        next && (
          <button
            onClick={() => {
              setBusy(true);
              setCursor(next);
            }}
          >
            Load more
          </button>
        )
      )}
    </>
  );
}
