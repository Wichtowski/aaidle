import type { ReactNode } from "react";
import { FaArrowRight, FaClockRotateLeft } from "react-icons/fa6";
import { Link, useLocation, useParams } from "react-router-dom";
import { useLocalProgress } from "@lib/storage/use-local-progress";
import {
  compactGameDate,
  firstGameDate,
  parseGameRouteDate,
} from "@lib/domain/challenges/historical-dates";
import { utcDate } from "@lib/utils/dates";
import { Button } from "../../ui/Button";
import { PageEyebrow } from "../../ui/PageEyebrow";
import { SiteNavbar } from "../../ui/SiteNavbar";

const launchDate = new Date(`${firstGameDate}T00:00:00Z`).toLocaleDateString("en-US", {
  day: "numeric",
  month: "long",
  timeZone: "UTC",
  year: "numeric",
});

export function HistoricalGameGuard({ children }: { children: ReactNode }) {
  const { date } = useParams();
  const { pathname } = useLocation();
  const progress = useLocalProgress();
  const selected = date ? parseGameRouteDate(date) : null;
  // The cached game day can be older than today, so it never lowers the upper bound.
  // The server still decides; this only avoids a request for an obviously invalid date
  const cachedDay = progress.streaks?.currentGameDate ?? "";
  const latestDay = cachedDay > utcDate() ? cachedDay : utcDate();
  if (date && (!selected || selected < firstGameDate || selected > latestDay)) {
    const basePath = pathname.slice(0, pathname.lastIndexOf("/"));
    const title = !selected
      ? "That isn’t a daily game date."
      : selected < firstGameDate
        ? "aAIdle wasn’t around yet."
        : "This day hasn’t happened yet.";
    return (
      <main className="page not-found-page">
        <SiteNavbar />
        <section aria-labelledby="historical-unavailable-title" className="not-found">
          <PageEyebrow>Daily game unavailable</PageEyebrow>
          <h1 id="historical-unavailable-title">{title}</h1>
          <p>
            aAIdle started on {launchDate}. Every day since then has its own daily game, from the
            first one through today’s.
          </p>
          <div className="not-found__actions">
            <Button variant="primary" color="black" to={basePath}>
              Play today’s game <FaArrowRight aria-hidden="true" />
            </Button>
            <Link
              className="not-found__classic-link"
              to={`${basePath}/${compactGameDate(firstGameDate)}`}
            >
              <FaClockRotateLeft aria-hidden="true" /> Play the first day
            </Link>
          </div>
        </section>
      </main>
    );
  }
  return children;
}
