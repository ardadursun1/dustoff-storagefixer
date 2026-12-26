import { useEffect, useState } from "react";
import { Check, FolderOpen, Loader2, Plus, Save, X } from "lucide-react";

import { getConfig, pickDirectory, saveConfig } from "../api";
import { useI18n } from "../i18n";
import type { CustomRule } from "../types";

interface SettingsViewProps {
  theme: "dark" | "light";
  onChangeTheme: (theme: "dark" | "light") => void;
}

export function SettingsView({ theme, onChangeTheme }: SettingsViewProps) {
  const { locale, setLocale, t } = useI18n();
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [savedNotice, setSavedNotice] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [configPath, setConfigPath] = useState("");
  const [defaultPath, setDefaultPath] = useState("");
  const [ignorePaths, setIgnorePaths] = useState<string[]>([]);
  const [minAgeDays, setMinAgeDays] = useState("");
  const [customRules, setCustomRules] = useState<CustomRule[]>([]);

  useEffect(() => {
    let active = true;
    setLoading(true);
    getConfig()
      .then((res) => {
        if (!active) return;
        setConfigPath(res.path);
        setDefaultPath(res.config.default_path ?? "");
        setIgnorePaths(res.config.ignore_paths ?? []);
        setMinAgeDays(
          res.config.min_age_days != null ? String(res.config.min_age_days) : "",
        );
        setCustomRules(res.config.custom_rules ?? []);
      })
      .catch((err) => {
        if (!active) return;
        setError(String(err));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, []);

  const handlePickDefaultPath = async () => {
    const selected = await pickDirectory(defaultPath || undefined);
    if (selected) {
      setDefaultPath(selected);
      setSavedNotice(false);
    }
  };

  const handleAddIgnorePath = async () => {
    const selected = await pickDirectory(defaultPath || undefined);
    if (selected && !ignorePaths.includes(selected)) {
      setIgnorePaths((prev) => [...prev, selected]);
      setSavedNotice(false);
    }
  };

  const handleRemoveIgnorePath = (target: string) => {
    setIgnorePaths((prev) => prev.filter((p) => p !== target));
    setSavedNotice(false);
  };

  const handleSave = async () => {
    setSaving(true);
    setError(null);
    setSavedNotice(false);
    const trimmedAge = minAgeDays.trim();
    const parsedAge =
      trimmedAge === "" ? null : Math.max(0, Number.parseInt(trimmedAge, 10));

    try {
      const res = await saveConfig({
        default_path: defaultPath.trim() === "" ? null : defaultPath.trim(),
        ignore_paths: ignorePaths,
        min_age_days: Number.isFinite(parsedAge) ? parsedAge : null,
        custom_rules: customRules,
      });
      setConfigPath(res.path);
      setSavedNotice(true);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div
        className="flex h-64 items-center justify-center gap-2 text-xs"
        style={{ color: "var(--text-muted)" }}
      >
        <Loader2 className="h-4 w-4 animate-spin" />
        <span>{t("settings.loading")}</span>
      </div>
    );
  }

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="min-h-0 flex-1 overflow-auto p-6">
        <div className="mx-auto flex max-w-2xl flex-col gap-5">
          <div>
            <h1 className="text-base font-semibold" style={{ color: "var(--text)" }}>
              {t("settings.title")}
            </h1>
            <p className="mt-0.5 text-xs" style={{ color: "var(--text-muted)" }}>
              {t("settings.subtitle")}
            </p>
          </div>

          {error && (
            <div
              className="rounded-md border px-3 py-2 text-xs"
              style={{
                background: "var(--danger-bg)",
                borderColor: "var(--danger-border)",
                color: "var(--danger)",
              }}
            >
              {error}
            </div>
          )}

          {/* Appearance & Language */}
          <section
            className="rounded-md border p-4"
            style={{ background: "var(--surface)", borderColor: "var(--border)" }}
          >
            <h2
              className="mb-3 text-xs font-semibold uppercase tracking-wider"
              style={{ color: "var(--text-muted)" }}
            >
              {t("settings.appearance")}
            </h2>

            <div className="flex flex-wrap items-center justify-between gap-4 py-1.5">
              <span className="text-xs" style={{ color: "var(--text)" }}>
                {t("settings.language")}
              </span>
              <div className="flex items-center gap-1">
                {(["tr", "en"] as const).map((lang) => {
                  const active = locale === lang;
                  return (
                    <button
                      key={lang}
                      type="button"
                      onClick={() => setLocale(lang)}
                      className="h-7 cursor-pointer rounded-md border px-3 text-xs font-medium transition-colors"
                      style={{
                        background: active ? "var(--surface-hover)" : "transparent",
                        borderColor: active ? "var(--accent)" : "var(--border)",
                        color: active ? "var(--text)" : "var(--text-muted)",
                      }}
                    >
                      {lang === "tr" ? "Türkçe" : "English"}
                    </button>
                  );
                })}
              </div>
            </div>

            <div
              className="mt-2 flex flex-wrap items-center justify-between gap-4 border-t pt-3"
              style={{ borderColor: "var(--border)" }}
            >
              <span className="text-xs" style={{ color: "var(--text)" }}>
                {t("settings.theme")}
              </span>
              <div className="flex items-center gap-1">
                {(["dark", "light"] as const).map((mode) => {
                  const active = theme === mode;
                  return (
                    <button
                      key={mode}
                      type="button"
                      onClick={() => onChangeTheme(mode)}
                      className="h-7 cursor-pointer rounded-md border px-3 text-xs font-medium transition-colors"
                      style={{
                        background: active ? "var(--surface-hover)" : "transparent",
                        borderColor: active ? "var(--accent)" : "var(--border)",
                        color: active ? "var(--text)" : "var(--text-muted)",
                      }}
                    >
                      {mode === "dark"
                        ? t("settings.themeDark")
                        : t("settings.themeLight")}
                    </button>
                  );
                })}
              </div>
            </div>
          </section>

          {/* Default Scan Path */}
          <section
            className="rounded-md border p-4"
            style={{ background: "var(--surface)", borderColor: "var(--border)" }}
          >
            <label
              htmlFor="default-path-input"
              className="mb-2 block text-xs font-medium"
              style={{ color: "var(--text)" }}
            >
              {t("settings.defaultPath")}
            </label>
            <div className="flex items-center gap-1.5">
              <input
                id="default-path-input"
                type="text"
                value={defaultPath}
                onChange={(e) => {
                  setDefaultPath(e.target.value);
                  setSavedNotice(false);
                }}
                placeholder={t("settings.defaultPathPlaceholder")}
                className="h-8 min-w-0 flex-1 rounded-md border px-2.5 font-mono text-xs outline-none placeholder:text-[var(--text-muted)]"
                style={{
                  background: "var(--bg)",
                  borderColor: "var(--border)",
                  color: "var(--text)",
                }}
              />
              <button
                type="button"
                onClick={() => void handlePickDefaultPath()}
                className="flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium hover:bg-[var(--surface-hover)]"
                style={{
                  background: "var(--bg)",
                  borderColor: "var(--border)",
                  color: "var(--text)",
                }}
              >
                <FolderOpen className="h-3.5 w-3.5" style={{ color: "var(--text-muted)" }} />
                <span>{t("topbar.pickFolder")}</span>
              </button>
              <button
                type="button"
                disabled={!defaultPath}
                onClick={() => {
                  setDefaultPath("");
                  setSavedNotice(false);
                }}
                className="h-8 shrink-0 cursor-pointer rounded-md border px-2.5 text-xs disabled:opacity-40"
                style={{
                  background: "var(--bg)",
                  borderColor: "var(--border)",
                  color: "var(--text-muted)",
                }}
              >
                {t("common.clear")}
              </button>
            </div>
          </section>

          {/* Ignored Paths */}
          <section
            className="rounded-md border p-4"
            style={{ background: "var(--surface)", borderColor: "var(--border)" }}
          >
            <div className="mb-2 flex items-center justify-between gap-2">
              <span className="text-xs font-medium" style={{ color: "var(--text)" }}>
                {t("settings.ignorePaths")}
              </span>
              <button
                type="button"
                onClick={() => void handleAddIgnorePath()}
                className="flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2.5 text-xs font-medium hover:bg-[var(--surface-hover)]"
                style={{
                  background: "var(--bg)",
                  borderColor: "var(--border)",
                  color: "var(--text)",
                }}
              >
                <Plus className="h-3.5 w-3.5" />
                <span>{t("settings.addFolder")}</span>
              </button>
            </div>

            {ignorePaths.length === 0 ? (
              <div
                className="rounded-md border px-3 py-3 text-xs"
                style={{
                  background: "var(--bg)",
                  borderColor: "var(--border)",
                  color: "var(--text-muted)",
                }}
              >
                {t("settings.ignoreEmpty")}
              </div>
            ) : (
              <div
                className="divide-y divide-[var(--border)] overflow-hidden rounded-md border"
                style={{ background: "var(--bg)", borderColor: "var(--border)" }}
              >
                {ignorePaths.map((path) => (
                  <div
                    key={path}
                    className="flex items-center justify-between gap-2 px-3 py-1.5 text-xs"
                  >
                    <span
                      className="min-w-0 flex-1 truncate font-mono text-[11px]"
                      style={{ color: "var(--text)" }}
                      title={path}
                    >
                      {path}
                    </span>
                    <button
                      type="button"
                      onClick={() => handleRemoveIgnorePath(path)}
                      title={t("settings.removeFolder")}
                      aria-label={t("settings.removeFolder")}
                      className="cursor-pointer rounded p-1 hover:bg-[var(--danger-bg)] hover:text-[var(--danger)]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      <X className="h-3.5 w-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </section>

          {/* Minimum Project Age */}
          <section
            className="rounded-md border p-4"
            style={{ background: "var(--surface)", borderColor: "var(--border)" }}
          >
            <label
              htmlFor="min-age-input"
              className="mb-2 block text-xs font-medium"
              style={{ color: "var(--text)" }}
            >
              {t("settings.minAge")}
            </label>
            <input
              id="min-age-input"
              type="number"
              min={0}
              value={minAgeDays}
              onChange={(e) => {
                setMinAgeDays(e.target.value);
                setSavedNotice(false);
              }}
              placeholder={t("settings.minAgePlaceholder")}
              className="h-8 w-56 rounded-md border px-2.5 font-mono text-xs outline-none placeholder:font-sans placeholder:text-[var(--text-muted)]"
              style={{
                background: "var(--bg)",
                borderColor: "var(--border)",
                color: "var(--text)",
              }}
            />
          </section>
        </div>
      </div>

      {/* Save bar */}
      <div
        className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t px-6 py-2.5"
        style={{ background: "var(--surface)", borderColor: "var(--border)" }}
      >
        <div
          className="min-w-0 truncate font-mono text-[11px]"
          style={{ color: "var(--text-muted)" }}
          title={configPath}
        >
          {t("settings.configFile")} {configPath}
        </div>

        <div className="flex shrink-0 items-center gap-3">
          {savedNotice && (
            <span
              className="flex items-center gap-1 text-xs font-medium"
              style={{ color: "var(--success)" }}
            >
              <Check className="h-3.5 w-3.5" />
              {t("settings.saved")}
            </span>
          )}

          <button
            type="button"
            disabled={saving}
            onClick={() => void handleSave()}
            className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-3 text-xs font-medium disabled:opacity-60"
            style={{ background: "var(--accent)", color: "var(--accent-fg)" }}
          >
            {saving ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Save className="h-3.5 w-3.5" />
            )}
            <span>{t("common.save")}</span>
          </button>
        </div>
      </div>
    </div>
  );
}
