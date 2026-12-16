import { ReleaseNotesBell } from "./ReleaseNotesBell";
import { useId, useState, type ReactNode } from "react";
import { Link } from "react-router-dom";
import { canManageUsers } from "@lib/auth/permissions";
import { useLocalProgress } from "@lib/storage/use-local-progress";
import { SignOutConfirmation } from "../auth/SignOutConfirmation";
import { useAuth } from "../auth/useAuth";
import { BuyMeCoffeeLink } from "./BuyMeCoffeeLink";

export function SiteNavbar({
  children,
  hardcore = false,
}: {
  children?: ReactNode;
  hardcore?: boolean;
}) {
  const { hardcoreUnlocked, unavailable, user, signOut, retry } = useAuth();
  const progress = useLocalProgress();
  const hellModeEnabled = Boolean(user && hardcoreUnlocked && progress.preferences.hellMode);
  const infernal = hardcore || hellModeEnabled;
  const [menuOpen, setMenuOpen] = useState(false);
  const [signOutConfirmationOpen, setSignOutConfirmationOpen] = useState(false);
  const menuId = useId();
  const labels = infernal
    ? {
        profile: "Soul",
        privacy: "Pacts",
        credits: "Infernal credits",
        issues: "Report a demon",
        signIn: "Enter the circle",
        signOut: "Leave the circle",
      }
    : {
        profile: "Profile",
        privacy: "Privacy",
        credits: "Credits",
        issues: "Report an issue",
        signIn: "Sign in",
        signOut: "Sign out",
      };

  return (
    <>
      <nav aria-label="Main navigation" className="site-navbar">
        <Link aria-label="aAIdle home" className="brand" to="/">
          a<span>AI</span>dle
        </Link>
        <ReleaseNotesBell />
        <button
          aria-controls={menuId}
          aria-expanded={menuOpen}
          aria-label={menuOpen ? "Close navigation menu" : "Open navigation menu"}
          className="site-navbar__menu-toggle"
          onClick={() => setMenuOpen((open) => !open)}
          type="button"
        >
          <span aria-hidden="true" />
          <span aria-hidden="true" />
          <span aria-hidden="true" />
        </button>
        <div
          className={`site-navbar__actions${menuOpen ? " site-navbar__actions--open" : ""}`}
          id={menuId}
          onClick={() => setMenuOpen(false)}
        >
          {children}
          {unavailable && (
            <button className="site-navbar__auth" onClick={retry} type="button">
              Reconnect
            </button>
          )}
          <Link to="/profile" prefetch="intent">
            {labels.profile}
          </Link>
          {user && canManageUsers(user.permission) && (
            <Link to="/admin" prefetch="intent">
              Admin
            </Link>
          )}
          <Link to="/privacy/v1" prefetch="intent">
            {labels.privacy}
          </Link>
          <Link to="/credits" prefetch="intent">
            {labels.credits}
          </Link>
          {user && !user.disabled && (
            <Link to="/report-issue" prefetch="intent">
              {labels.issues}
            </Link>
          )}
          {user ? (
            <button
              className="site-navbar__auth"
              onClick={() => setSignOutConfirmationOpen(true)}
              type="button"
            >
              {labels.signOut}
            </button>
          ) : (
            <Link to="/login">{labels.signIn}</Link>
          )}
          <BuyMeCoffeeLink hardcore={infernal} />
        </div>
      </nav>
      <SignOutConfirmation
        onClose={() => setSignOutConfirmationOpen(false)}
        onConfirm={signOut}
        open={signOutConfirmationOpen}
      />
    </>
  );
}
