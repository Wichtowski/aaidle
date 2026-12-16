# AIdle API v1

All public routes are under `/api/v1`.
There are no unversioned API routes and no `/api/v1` compatibility routes in this service.
All JSON fields use camelCase.

## Error responses

Errors use this structure:

```json
{
  "error": {
    "code": "DUPLICATE_GUESS",
    "message": "This model has already been guessed."
  }
}
```

The API returns `400` for invalid input, `404` for missing resources, `409` for conflicting guesses, `413` for a request body over 16 KB, `429` for persisted application rate limits, and `500` without internal details for unexpected errors. A `429` response includes `Retry-After`; the reverse proxy or CDN may enforce additional coarse limits before a request reaches the API.

## `GET /api/v1/health`

Requires an `x-aaidle-health-key` header whose value exactly matches `HEALTH_KEY`.
Returns process health without a database query. The version is the deployed release tag.
Requests without a valid key receive an empty `401 Unauthorized` response.

```json
{
  "status": "ok",
  "service": "aidle-api",
  "apiVersion": "v1",
  "version": "v0.1.0"
}
```

## `GET /api/v1/health/ready`

Returns the same response after checking database connectivity.
It requires the same `x-aaidle-health-key` header. Use this for authenticated readiness checks.

## `GET /api/v1/models`

Returns public model discovery records.
The response is cacheable for five minutes locally and one hour in a shared proxy.

Query parameters:

| Parameter | Default | Limits         | Meaning                   |
| --------- | ------- | -------------- | ------------------------- |
| `cursor`  | none    | 128 characters | Continue after a model ID |
| `limit`   | `50`    | 1-100          | Maximum records returned  |

```json
{
  "models": [
    {
      "id": "gpt-4o",
      "name": "GPT-4o",
      "providerName": "OpenAI",
      "familyName": "GPT",
      "aliases": ["GPT 4o"]
    }
  ],
  "nextCursor": "gpt-4o"
}
```

## Game routes

Anonymous game ownership is established by the signed, HTTP-only `aaidle_player` cookie. The API creates this essential cookie on the first game request and derives every anonymous progress read and write from it. Caller-provided `playerId` values are retained temporarily for request compatibility but are ignored for ownership. The cookie uses `SameSite=Strict`, is scoped to `/api/v1`, and is marked `Secure` in production.

All game guess and Timeline attempt mutations require an `Origin` exactly matching `APP_ORIGIN`, because anonymous browsers send their player cookie automatically. Authenticated browser mutations additionally require the existing CSRF token.

`GET /api/v1/games/classic/{category}/{difficulty}` returns the public Classic challenge, exactly eligible model pool, displayed comparison columns, and global completion count.
The six focused categories are `llm`, `cv`, `nlp`, `object-detection`, `classical-ml`, and `filters`.
Focused categories support `normal` and `challenge` difficulties.
Hardcore is the seventh legacy Classic category and an access-controlled configuration, exposed cleanly as `GET /api/v1/games/classic/hardcore`.
The legacy data records it as `classic:hardcore:hardcore`, which is an internal storage mode rather than a public route shape.

`POST /api/v1/games/classic/challenges/{challengeId}/guesses` accepts a typed Classic guess with `guessedModelId`.
Accepted attempts must be sequential relative to server-persisted history. The maximum number of stored guesses for one player and challenge is the exact eligible model-pool size, not a fixed client-provided value.
`GET /api/v1/games/classic/challenges/{challengeId}/stats` returns answer-safe aggregate statistics.
`POST /api/v1/games/classic/challenges/{challengeId}/trajectory` returns the exact eligible model space only after the caller has a persisted account completion or a HMAC-signed trajectory token issued with a correct Classic guess.
The signed token is bound to that challenge and answer model and does not disclose either value.
`POST /api/v1/games/classic/hardcore/access` grants permanent account access only when the signed-in account has completed all six distinct focused Classic Challenge boards on the current UTC date.
Generic `/challenges/*` routes are not part of the public v2 contract.

`GET /api/v1/games/emoji/{difficulty}` returns an answer-safe Emoji challenge, its initially available clues, public entity choices, and global completion count. Supported difficulties are `normal`, `challenge`, and access-controlled `hardcore`.
`GET /api/v1/games/emoji/challenges/{challengeId}/hints` returns the clues earned by the cookie-owned player.
`POST /api/v1/games/emoji/challenges/{challengeId}/guesses` accepts retry-safe `playerId`, `requestId`, `attemptNumber`, and `guessedEntityId` fields. The server validates and records every accepted guess, so rejected or duplicate requests cannot change progress.
Attempts must be sequential, and their hard limit is the eligible entity-pool size for the challenge difficulty.
Emoji image clues may reference `/emoji-visual/`, `/common/`, or shared `/logo-visual/` public files.
Emoji supports curated `emoji`, `architecture`, `algorithm`, and `operator` entities. Selection and clue variants are deterministic for a day and difficulty without exposing the selected answer in public responses.

`GET /api/v1/games/logo/normal` returns the daily Logo challenge, its independent catalog answer pool, and server-authoritative reveal progress. The safe progress object contains a player-scoped API image URL, profile-specific reveal settings, the current and maximum image revisions, unlocked clues, and solved state.
Logo progress in game, guess, and history responses includes `revealProfile`. A `null` profile serves the original image bytes without resizing, cropping, blurring, or other image processing. `"progressive-zoom"` includes `focalPoint` (`x` and `y` in 0–512). `"gaussian-blur"` includes `blurStartStrength` and `blurStepStrength` instead and omits `focalPoint`; both strengths must be finite numbers greater than 0 and at most 64. The API blurs the full image, resized to fit 512×512 while preserving its aspect ratio. The Gaussian sigma is `max(blurStartStrength - imageRevision * blurStepStrength, 0)`. Revision is capped at seven for both profiles, and server-confirmed completion always returns an unblurred image regardless of the remaining strength. Unlocked auxiliary image clues are served unblurred. Rendered cache keys include the profile and its parameters; downloading the original remains shared across profiles.
`GET /api/v1/games/logo/challenges/{challengeId}/image?v={variant}` resolves the anonymous or authenticated player identity and serves the authorized server-rendered crop. For the main image, a requested variant that does not equal the caller's persisted revision returns `404`; only `v=solved` after a server-confirmed solve returns the full main image. Unlocked image clues use the `clue-{index}` variants described below. Source images are public static files under `public/`, while catalog JSON remains backend-only. The API resolves the seed's root-relative `assetUrl` against `APP_ORIGIN` and downloads it without forwarding player cookies or following redirects. Only PNG/WebP source paths are accepted. Downloads are capped at 10 MiB and use `REQUEST_TIMEOUT_SECONDS`; decoding is bounded to 8192 pixels per dimension and a 128 MiB allocation limit. Unavailable, oversized, timed-out, redirected, or invalid image sources return `503` without disclosing the source URL. Failed downloads/decodes are not cached and can be retried after repairing the source. Originals have a 24-hour in-memory TTL; expiry also discards their rendered variants. Changing the active challenge or restarting the API clears both caches. Responses use private browser caching bounded by the next UTC challenge.
`GET /api/v1/games/logo/challenges/{challengeId}/guesses` restores accepted guesses and reveal progress. `POST` to the same route accepts retry-safe `requestId`, `guessedModelId`, and sequential `attemptNumber` fields. Every incorrect accepted guess advances the bounded image revision. Clues remain absent until their server-configured `afterIncorrectGuesses` threshold (a nonnegative integer); `0` makes a clue available in the initial game and history responses. Each clue contains `afterIncorrectGuesses`, `kind`, and `text`. Image clues also contain `imageUrl`, pointing to the protected image endpoint with `v=clue-{index}` (zero-based index in the ordered clues array); source asset URLs are not included in Logo challenge/guess responses. The image endpoint returns 404 for locked, nonexistent, non-image, or malformed clue variants and expired challenges. Catalog entries may use educational, general, or image clues. The browser records opened clues locally for the current player and challenge, marks them viewed, and counts each once in completion/share summaries; this presentation state never grants access to clues. A correct guess never serializes the hidden answer field.
When a session is authenticated, both Logo read routes and guess writes resolve the account's canonical player ID before accessing progress. A stale client attempt returns the stable `STALE_GUESS_STATE` conflict without exposing the server's expected attempt number; the browser reloads authoritative history instead of displaying duplicate or sequence errors.

`GET /api/v1/games/timeline/{difficulty}` returns an answer-safe Timeline challenge and progress.
Normal and Challenge puzzles use distinct release years.
Hardcore may contain multiple items from one year only when every item in that same-year group has a full `YYYY-MM-DD` date, so the chronological order remains unambiguous.
Timeline attempt placements use `0` for an incorrect position, `1` for an exact position, and `2` when the submitted item shares the expected position's year but is not in its exact position.
The attempt response also returns `revealedModels` containing date metadata only for models in exact positions.
Speedrun requires authentication.
Before the timer starts, the Speedrun response returns an empty `movableModels` array so covered cards do not expose canonical model identifiers.
`POST /api/v1/games/timeline/challenges/{challengeId}/start` records the first card-drop timestamp for the signed-in player and challenge idempotently.
It returns the server timestamp as `startedAt` together with the revealed `movableModels`, without release-date metadata.
The timestamp is included in subsequent Speedrun progress and is used by the server to calculate the completion time.
`POST /api/v1/games/timeline/challenges/{challengeId}/give-up` idempotently marks a started, unsolved Speedrun as unfinished. The server returns `givenUpAt`, includes it as `speedrunGivenUpAt` in subsequent progress, and rejects later submissions for that run.
`GET /api/v1/games/timeline/challenges/{challengeId}/leaderboard` returns the top ten completed Speedruns for that challenge with display name, submission count, and server-measured duration.
Entries rank by fewer submissions, then by duration when submission counts tie.
When the request has an authenticated session, `isCurrentUser` identifies that account's entry without exposing its user ID.
`GET /api/v1/games/timeline/leaderboard` returns the same leaderboard for the current UTC Speedrun challenge and is public.
`GET /api/v1/games/timeline/leaderboard/{date}` returns a historical daily leaderboard, where `date` uses `YYYYMMDD` format.
Valid dates without a recorded Speedrun return an empty `entries` array.
`GET /api/v1/games/timeline/leaderboard/global` returns public top-ten rankings for fastest completion, average completion time, and total completed Speedruns.
Each global entry includes completed Speedruns, average time, average submissions, fastest time, and up to 30 recent completed runs for charting.
Global responses expose display names and aggregate run data without exposing account IDs or email addresses.
Leaderboard display names use the saved username, or the part before `@` in the account email when no username is set.
Before the Speedrun start endpoint is called, movable card names and metadata are returned as covered placeholders.

Classic, Emoji, and Logo guess requests share persisted abuse limits: 400 requests per minute for a player and challenge, 1,700 per player per hour, 600 per client IP per minute, and 5,000 per client IP per hour. IPv6 addresses are grouped by `/64`, and all subjects are HMAC-hashed before storage. Exact request replays and duplicate answers cannot add another guess event, but every HTTP submission is still subject to request-rate limits.

## Authenticated historical daily games

Today's existing game routes remain unchanged and guest-accessible according to their existing mode restrictions.
Authenticated players can append a real calendar `YYYYMMDD` date to these retrieval routes:

- `GET /api/v1/games/classic/:category/:difficulty/:date`
- `GET /api/v1/games/classic/hardcore/:date`
- `GET /api/v1/games/timeline/:difficulty/:date`
- `GET /api/v1/games/emoji/:difficulty/:date`
- `GET /api/v1/games/logo/:difficulty/:date`

Malformed dates return `400`; dates before `20260811` or after the server's canonical UTC day return `404`, without generating a challenge or revealing future selections.
Valid dated requests require authentication (`401` for guests); disabled accounts are forbidden.
A dated request for today selects the same challenge as the clean route.
Existing difficulty/Hardcore access restrictions still apply.
Stored challenges are reused; first-time historical generation uses the requested date and the existing server selection/version semantics, with the Classic repeat cooldown measured against the days before the requested date.
A day that nobody opened before is therefore selected from the catalog as it is when first requested, and stays fixed from then on.
A stored day keeps its answer: when that answer has since left the catalog or the pool, the dated route returns `503` instead of rewriting the day or serving a game that cannot be won.
Only today's Logo game is repaired when its answer leaves the catalog.
`GET /api/v1/games/classic/hardcore/hardcore` remains an alias of today's Hardcore game.

Historical authorization is also enforced on challenge-ID gameplay reads and writes, including guesses, retry requests, hints, auto-placement, trajectory and Logo images.
Send challenge UUIDs directly, not percent-encoded spellings.
Account history reads use the canonical player even when the anonymous cookie differs.
The check applies to every path below `/games/{family}/challenges/{challengeId}`, whatever follows the ID, and an unknown game family returns `404`.
Only `GET /games/timeline/challenges/{challengeId}/leaderboard` is public by design.
Yesterday's challenge ID stays playable without an account for one hour after 00:00 UTC, so a game started before midnight can be finished; later it requires signing in like any past day.

Historical completions retain their original challenge date and actual server completion timestamp, restore by challenge ID, and remain idempotent.
They contribute to lifetime history and distributions, but never to qualifying daily streak days.
A historical Speedrun can be played, but daily and global Speedrun leaderboards only rank runs that were started on their challenge's own UTC day.
Older mode-stat updates/rebuilds now distinguish actual on-day wins; authenticated progress/history streak fields return the family-wide verified streak instead of deriving one from historical challenge dates.

Browser history routes are `/classic/:category/:date`, `/timeline/:date`, `/emoji/:date`, and `/logo/:date`.
Guests enter the existing sign-in flow and return to the dated page after a password sign-in.
A past day shows no next-game countdown.
Signed-in eyebrow arrows navigate one UTC calendar day, hide at launch/today, and return to the clean route when reaching today.
Direct dated URLs for today canonicalize after the server day is available.
Date changes remount game state before fetching, keeping previous solutions out of the loading view.
Timeline's cache may restore a draft arrangement, but accepted attempts, positional feedback and solved state come from the server.

## All-games daily completion

`GET /api/v1/games/daily-completion/today` resolves the canonical UTC day for guests and signed-in players.
`GET /api/v1/games/daily-completion/{YYYYMMDD}` uses the same authentication, real-date, launch and future bounds as historical game retrieval.
The signed player cookie or authenticated account's canonical player selects confirmed records; a client-supplied completion claim or player UUID is never accepted.

The response is `{ challengeDate, sequenceNumber: null, requirementVersion, groups, highestCompletedTier, allRequiredGamesComplete, hardcoreSweep, highestCelebratedTier, goatSeen }`.
Tiers are `normal`, `challenge`, `hardcore`, or null.
Each group has `{ id, label, completed, result, modifiers, results }`; each result has `{ id, label, completed, result, modifiers }`.
Result strings contain only confirmed guess/submission counts (`-` when missing); no answers, catalog IDs, dates of answer releases, Logo identifiers, or unsubmitted Timeline ordering appear.

The server-owned registry in `domain/daily_completion.rs` defines dated versions and snapshots the applicable requirements immutably in SQLite.
Version 1 requires six Classic categories (LLM, CV, NLP, OD, Classical ML, Filters), Emoji once at any existing difficulty as a non-tiered requirement, and tier-aware Timeline Normal/Challenge/Hardcore.
Speedrun does not substitute for a tiered Timeline requirement.
Logo is excluded until a later explicit version.
Classic has six Normal/Challenge games but one combined Hardcore: the Hardcore daily set retains all six Challenge categories and adds combined Classic Hardcore plus Timeline Hardcore and Emoji.
It does not invent six unavailable category Hardcores or change the existing unlock ritual.
A harder completion also satisfies an easier requirement, so a game played only on Challenge still counts toward the Normal set; an easier completion never satisfies a harder one.
When a game was solved on several difficulties, the row shows the result closest to the difficulty the awarded tier needs.
`hardcoreSweep` (the GOAT award, shown as 🐐) needs the complete Hardcore set and every game solved at its own highest difficulty: combined Classic Hardcore, Timeline Hardcore, and Emoji on Challenge or harder.
Each requirement names that difficulty as `highestTier` in the stored snapshot.
A Hardcore game the player actually solved is always listed, also while the Hardcore set is incomplete: combined Classic Hardcore as its own row, and Timeline Hardcore as an extra `timeline-hardcore` row when the Timeline row shows an easier result.
A Hardcore game that was not played never appears as a missing row for a Normal or Challenge summary.
Requirements disabled for invalid pools must be removed by a new dated version, not silently skipped.
Earlier snapshots are never replaced.
A date is snapshotted by its first read, including today's, so a new registry version must take effect from a later date; later reads of a snapshotted date perform no write.
Stored snapshots tolerate added fields, and fields added later must have a default.

`POST /api/v1/games/daily-completion/{today|YYYYMMDD}/seen` accepts `{ tier: "normal"|"challenge"|"hardcore"|null, goatSeen?: boolean }`.
It validates the requested presentation milestone against the current confirmed summary (unearned tiers/GOAT return 400) and merges authenticated presentation state monotonically by user/date/version.
It cannot create game completion.
Exact Origin is required; signed-in requests also require CSRF (or the existing bearer policy).
Guests keep only the equivalent presentation state in the version 1 local progress store; the summary itself always comes from the server, and a malformed stored value is dropped without resetting other progress.
Sign-in merges only server-verified milestones and sends an acknowledgement only when the browser is ahead of the server.
Invalid payloads return 400, disabled users 403, and normal historical availability errors retain their existing statuses.

The global dialog waits until the individual game's celebration closes, acknowledges only after rendering, traps/restores focus, and can be reopened from game UI or Profile.
It opens by itself only on game pages, for today's game and for a past day alike; other pages show the reopen button without interrupting.
When a game's own celebration does not open within a few seconds of a win, the summary stops waiting for it.
Only game pages poll for changes, and only while the tab is visible.
Clipboard failure does not affect completion and reveals the text summary for manual copying.
Copy text uses the challenge date, stable grouped results and 🏅/🏆/👑 with optional 🐐.
The modifier vocabulary is deliberately empty until owning game rules define/persist earned IDs; the formatter supports explicit modifier metadata without deriving achievements from UI state.

## Game-family daily streaks

`GET /api/v1/me/streaks` is available to guests and signed-in players and is served with `Cache-Control: no-store`.
Signed-in requests use the canonical account player; disabled accounts are rejected.
There is no streak increment/write endpoint and no accepted client streak counter or qualifying date.

The response contains `currentGameDate` (server UTC `YYYY-MM-DD`) and `classic`, `timeline`, `emoji`, and `logo` objects.
Each has `currentStreak`, `longestStreak`, `lastStreakDate` (nullable), and `securedToday`.
The list of qualifying days is not exposed.
Modes and categories share one streak within each family.
A streak remains active until a complete day is missed: a last completion yesterday still retains the current length, but does not secure today; older streaks show zero while retaining the longest length and last date.

A completion secures the challenge's own UTC day when the server accepts it on that day.
A game the player already started on its own day may be finished up to one hour after 00:00 UTC and still counts for that day; it never secures the following day.
Any other completion of a past challenge is stored but has no streak effect.

The completion paths record qualifying days in Rust, inside the transaction that stores the accepted winning event; there are no database triggers.
Migration `0025` backfills only existing on-day completions.
Sign-in merges these date sets before deduplicating game events, then derives counters from the contiguous history, preserving gaps and idempotency.
Browser state caches the validated response in the versioned progress store and refreshes after accepted game submissions, sign-in reconciliation, focus, and periodically while the tab is visible.
A cached response from an earlier day is never presented as secured or still running until the server confirms it.

## Progressive assistance

`GET /api/v1/games/classic/challenges/{challengeId}/hints` returns `{ hints, availableColumns, remainingHints }` for Classic Normal only.
Each unsuccessful accepted guess earns one hint credit.
`availableColumns` contains only displayed properties that have never matched exactly and have not been revealed; it never includes the name/answer column.
A solved board has no available columns or credits.

`POST` to the same route accepts only `{ "column": "provider" }`.
The player explicitly selects a displayed column.
Each persisted hint contains only `{ column, value }`, where `value` is a string, number, boolean, string array, or null (N/A); `release` reveals the year.
A category-specific column such as `architecture` or `trainingDatasets` reveals exactly the value the guess comparison and the board read for that column, including the shared fallback order across category details.
`toolUse` reveals `false` when the answer has no tool-calling metadata.
Only requested and previously persisted hints are returned.
Invalid/name/undisplayed columns return `400`; unavailable credit returns `409 HINT_NOT_AVAILABLE`; an already matched column returns `409 COLUMN_ALREADY_SOLVED`.
An already revealed column replays its persisted hint without consuming another credit, including after completion.
Classic Challenge and Hardcore return `403`; unknown challenges return `404`.

`GET /api/v1/games/timeline/challenges/{challengeId}/auto-place` returns `{ autoPlacements, incorrectSubmissions, unlockEvery, remainingAutoPlacements, availableCardIds }` for Normal (`unlockEvery = 3`) and Challenge (`5`).
Each incorrect server-accepted submission contributes cumulatively; retries and correct submissions do not add a miss.
`autoPlacements` contains `{ cardId, position }` only for cards explicitly chosen previously.
Available card IDs use the public shuffled tray order, never solution order.
Anchors and previously exact or auto-placed cards cannot be selected.
A completed board offers no further assistance.

`POST` to the same route accepts only `{ "cardId": "t-sne" }`, persists the selected correct position, and consumes one earned credit.
Repeated requests for that card replay without further consumption.
Invalid card IDs return `400`; unavailable credit returns `409 AUTO_PLACE_NOT_AVAILABLE`; already resolved cards return `409 CARD_ALREADY_RESOLVED`.
Speedrun and Hardcore return `403`.
Later attempt submissions must preserve all auto-placed positions; moving one returns `400`.

Both assistance families use the cookie-owned player or the signed-in account's canonical player.
Browser mutations enforce exact Origin and authenticated CSRF.
Both `POST` routes consume the same per-IP and per-player rate limits as guess submissions and return `429 RATE_LIMITED` when exhausted.
Progress reconciliation merges and deduplicates server-persisted assistance when linking a guest to an account; local assistance is only a versioned presentation cache.
The first authenticated request from a browser whose guest player is not linked to any account links and merges that player, so guest assistance and attempts follow the account even when the browser never uploads its local progress.
Neither route reveals future hint values, unresolved card positions, or hidden answer IDs.
Emoji has no additional assistance routes.

## Session routes

All browser account mutations require an `Origin` exactly matching `APP_ORIGIN`.
Authenticated browser mutations additionally use double-submit CSRF protection: the frontend copies the readable `aaidle_csrf` cookie into the `X-AAIdle-CSRF-Token` header. The opaque `aaidle_session` and one-time-token cookies remain `HttpOnly` and `SameSite=Lax`; all authentication cookies are marked `Secure` in production.
Authentication request limits are persisted in SQLite and keyed by an HMAC of the validated client IP and normalized email address. Password-session and API-token authentication each allow 100 attempts per five-minute window; registration, verification, recovery, and account-deletion routes retain their stricter limits.

`POST /api/v1/auth/register` creates an unverified password account and sends a verification message through Resend.
The optional username must be 3-24 ASCII letters, numbers, underscores, or hyphens and must be unique regardless of letter case.
Production reserves `admin@aaidle.com` for the local fixture and does not create that address through password registration or OAuth.
It always returns `202` for an existing or reserved account to avoid account enumeration.
In non-production without `RESEND_API_KEY`, the response includes `activationUrl` for local development.

`PUT /api/v1/auth/username` sets or removes the authenticated account's public username and returns `409 USERNAME_TAKEN` if another account already uses it, regardless of letter case.
`POST /api/v1/auth/password` rotates any existing browser session and creates new `aaidle_session` and CSRF cookies after password verification. It does not return a bearer token.
`GET /api/v1/auth/me` returns the session account or `null`.
`POST /api/v1/auth/logout` deletes the session and clears both authentication cookies.
It also replaces the `aaidle_player` cookie with a new guest player, so the signed-out browser stops acting as the account's player.

External API clients can exchange password credentials at `POST /api/v1/auth/token`. This endpoint returns a short-lived, 15-minute bearer JWT and does not create a browser session or refresh token. Browser code does not call this endpoint or store JWTs.

`POST /api/v1/auth/email-verification` requests another email-verification message.
`GET /api/v1/auth/email-verification/verify?token={token}` consumes the one-time token and redirects to the login page.

`POST /api/v1/auth/password-reset` accepts an email address and always responds with `202` after rate limiting.
`GET /api/v1/auth/password-reset/verify?token={token}` stores the short-lived reset token in an HTTP-only cookie and redirects to the password reset page.
`POST /api/v1/auth/password-reset/complete` consumes that token, invalidates old sessions, and starts a newly rotated session.

`POST /api/v1/auth/account-deletion` requires authentication within the previous 15 minutes and sends a five-minute confirmation message.
`GET /api/v1/auth/account-deletion/verify?token={token}` stores the short-lived confirmation token in an HTTP-only cookie and redirects to the deletion page.
`GET /api/v1/auth/account-deletion/status` verifies that the active recent session and deletion token belong to the same account. It returns only authorization state, token expiry, and a masked email address; direct visits to the deletion page redirect back to the profile when authorization is absent.
`POST /api/v1/auth/account-deletion/complete` requires the exact `DELETE {maskedEmail}` confirmation phrase, same-account recent session, one-time token, Origin, and CSRF token. It atomically deletes the account and clears account cookies.

`GET /api/v1/auth/oauth/github` and `GET /api/v1/auth/oauth/google` start OAuth using a signed state cookie.
`GET /api/v1/auth/oauth/{provider}/callback` validates that state, exchanges the authorization code, links or creates the persisted identity, and starts a newly rotated session.
Both provider credentials must be configured together for a provider to be available.

`GET /api/v1/auth/progress` returns the authenticated account's compact persisted synchronization state or `null`.
The response contains the canonical player ID, recent game timestamps, current Classic summary statistics, and synchronized UI preferences.
Game status is derived from `completedAt`, and guess details remain available through the history and game-specific endpoints.
`PUT /api/v1/auth/progress` performs one account reconciliation after login or registration, linking the anonymous player ID and merging server-accepted game records.
After successful reconciliation, the browser uses its bounded tab cache or `GET /api/v1/auth/progress` on subsequent loads instead of repeating the linking write.
New anonymous progress still triggers reconciliation so accepted device activity can be linked safely.
Clients may send `Prefer: return=minimal` to receive `204 No Content` after a successful update instead of reloading the synchronization state.
The account retains its original player ID, deduplicates guesses by request ID, keeps solved games solved, preserves the earliest completion timestamp, and recalculates Classic saved-game statistics.
A progress entry creates an account completion only when the persisted player ID has a matching server-accepted correct guess.
Client preferences never grant Hardcore access.
`PATCH /api/v1/auth/progress/preferences` updates only `hasSeenClassicHowToPlay`, `innerCircleActive`, `hellMode`, and `hasAutoplayedHardcoreSoundtrack` after an explicit client-side preference change.
Reconciliation preserves existing account preferences; toggle changes use the dedicated preference route.
Accepted guesses and completions are persisted by their game-specific endpoints rather than repeated whole-progress synchronization.
Active reconciliation games must reference distinct Classic challenge IDs, use valid RFC 3339 timestamps, and cannot start more than five minutes in the future.
The request body limit for this route is 16 KB.

## Admin and public configuration

`GET /api/v1/admin/users` is permission-protected, paginated at 50 rows, deterministically ordered, and supports escaped case-insensitive email and display-name search.
`GET /api/v1/admin/users/{userId}` returns the allowlisted account, completion, progress, Hardcore-access information, issue-report limit, and any pending limit-request timestamp required by the existing admin interface.
`PATCH /api/v1/admin/users/{userId}` and `DELETE /api/v1/admin/users/{userId}` require a non-disabled superadmin and same-origin requests. Issue-report limits may be set from 0 (reporting disabled) to 1,000; changing the limit clears its pending increase request.
The `DELETE` route preserves legacy behavior by deleting one saved cloud-progress guess, not by deleting the account or anonymous aggregate game events.
`GET` and `PUT /api/v1/admin/settings/hardcore-soundtrack` are superadmin-only.
The update accepts only public HTTPS SoundCloud URLs and `GET /api/v1/public-config` exposes only the normalized soundtrack URL.

## Issue reporting

`POST /api/v1/issues` requires a signed-in, non-disabled account and a same-origin request. It accepts a `game` of `classic`, `emoji`, `timeline`, or `logo`, a `title` from 8 to 120 characters, and a `description` from 20 to 5,000 characters, then creates an issue in the project tracker with the GitHub labels `user-report`, `needs-triage`, and the selected game using the server-side `GITHUB_ISSUES_TOKEN`. These server-assigned labels identify reports submitted through the app and awaiting initial review; clients do not choose triage labels. Each account may submit two reports per rolling 24-hour period by default; a superadmin may set an account's limit from 0 (reporting disabled) to 1,000. The endpoint returns the created issue URL. The GitHub token is never sent to the browser or logged.

`POST /api/v1/issues/limit-request` lets an authenticated account request a higher limit after its current rolling limit has been reached. Requests are idempotently stored on the account and exposed only in the protected admin user responses; changing the account's limit clears the pending request.

## Migration mapping

The current Node route handlers remain outside this backend for frontend migration compatibility.
The Rust service itself only exposes these v1 routes.

| Existing route family                                  | Rust v1 route                                                                       |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| `/api/v1/games/classic/*`                              | `/api/v1/games/classic/{category}/{difficulty}` and scoped Classic challenge routes |
| `/api/v1/games/classic/challenges/{challengeId}/stats` | `/api/v1/games/classic/challenges/{challengeId}/stats`                              |
| legacy model catalog in game payloads                  | `/api/v1/models`                                                                    |

## Classic release notes

`GET /api/v1/release-notes` returns `events`, `nextCursor`, `latestId` and `unreadCount`. Omit `category` for all changes or supply one of the six focused Classic category IDs. Pass the previous positive `nextCursor` as `cursor` to continue. Invalid filters or cursors return 400. Each page contains up to 20 complete model groups, newest first. A null cursor ends the list.

Events contain a positive integer `id`, `runId`, `modelId`, historical `modelName`, `changeType` (added, updated, retired or restored), `fieldName`, `previousValue`, `nextValue`, `occurredAt` (Unix milliseconds), `categories` and `isRead`. Only updates carry field names and values. Category details use dotted paths. Categories include both previous and current memberships. Group by run and model, then format dates in the player's time zone.

`GET /api/v1/release-notes/summary` returns only `latestId` (zero before any changes) and `unreadCount`. Both counts are global across categories. Guests receive the total event count and apply their local reads. Signed-in responses include account reads.

`POST /api/v1/release-notes/read` requires authentication and the usual origin and CSRF checks for browser sessions. Send either `{"eventIds":[1,2]}` (1–500 positive integers) or `{"throughId":42}` to mark all existing changes through that ID. Returns 204. Repeated and unknown IDs have no effect. Invalid payloads return 400, unauthenticated requests 401 and failed browser security checks 403.
