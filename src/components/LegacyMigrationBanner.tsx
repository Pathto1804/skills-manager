import { useEffect, useState } from "react";
import { ArrowRight, FolderInput, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router-dom";
import { useApp } from "../context/AppContext";
import * as api from "../lib/tauri";
import { compactHomePath } from "../utils";

export const LEGACY_MIGRATION_BANNER_DISMISSED_KEY =
  "skills-master.legacyMigrationBannerDismissed";

export function LegacyMigrationBanner() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { managedSkills, loading } = useApp();
  const [dismissed, setDismissed] = useState(() => {
    try {
      return localStorage.getItem(LEGACY_MIGRATION_BANNER_DISMISSED_KEY) === "1";
    } catch {
      return false;
    }
  });
  const [info, setInfo] = useState<api.LegacyInstallInfo | null>(null);

  useEffect(() => {
    if (loading || dismissed || managedSkills.length > 0) {
      return;
    }
    let cancelled = false;
    void api
      .detectLegacySkillsManager()
      .then((res) => {
        if (!cancelled && res && typeof res === "object" && "detected" in res) {
          setInfo(res);
        }
      })
      .catch(() => {
        // Silent: banner simply stays hidden when probe fails.
      });
    return () => {
      cancelled = true;
    };
  }, [loading, dismissed, managedSkills.length]);

  if (
    loading ||
    dismissed ||
    managedSkills.length > 0 ||
    !info?.detected ||
    !info.current_library_empty ||
    info.skill_count <= 0
  ) {
    return null;
  }

  const handleDismiss = () => {
    setDismissed(true);
    try {
      localStorage.setItem(LEGACY_MIGRATION_BANNER_DISMISSED_KEY, "1");
    } catch {
      // Ignore storage errors.
    }
  };

  return (
    <div className="app-panel flex flex-wrap items-center justify-between gap-3 border border-accent-border bg-accent-bg p-4">
      <div className="flex min-w-0 flex-1 items-start gap-3">
        <div className="mt-0.5 rounded-md border border-accent-border bg-surface p-2 text-accent">
          <FolderInput className="h-4 w-4" />
        </div>
        <div className="min-w-0 flex-1">
          <h3 className="text-[14px] font-semibold text-primary">
            {t("legacyMigration.bannerTitle")}
          </h3>
          <p className="mt-0.5 text-[12px] leading-5 text-secondary">
            {t("legacyMigration.bannerBody", {
              skills: info.skill_count,
              presets: info.preset_count,
              path: info.legacy_base_dir ? compactHomePath(info.legacy_base_dir) : "~/.skills-manager",
            })}
          </p>
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-2">
        <button
          type="button"
          onClick={() => navigate("/settings#legacy-migration")}
          className="app-button-primary h-[34px]"
        >
          {t("legacyMigration.goToSettings")}
          <ArrowRight className="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          onClick={handleDismiss}
          title={t("legacyMigration.dismiss")}
          aria-label={t("legacyMigration.dismiss")}
          className="rounded-md p-1.5 text-muted transition-colors hover:bg-surface-hover hover:text-secondary"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </div>
  );
}
