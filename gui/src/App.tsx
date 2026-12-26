import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  analyzeDir,
  cancelScan,
  deleteAnalyzedPaths,
  deletePaths,
  getDefaultPath,
  getQuickPaths,
  pickDirectory,
  revealInExplorer,
  scanArtifacts,
  scanDuplicates,
  scanLargeFiles,
} from "./api";
import { ConfirmDeleteModal } from "./components/ConfirmDeleteModal";
import { DeleteResultBanner } from "./components/DeleteResultBanner";
import { DiskAnalyzerView } from "./components/DiskAnalyzerView";
import { DuplicatesView } from "./components/DuplicatesView";
import { LargeFilesView } from "./components/LargeFilesView";
import { QuickCleanView } from "./components/QuickCleanView";
import { SettingsView } from "./components/SettingsView";
import { Sidebar } from "./components/Sidebar";
import { TopBar } from "./components/TopBar";
import {
  createTranslator,
  getStoredLocale,
  I18nContext,
  setStoredLocale,
  type Locale,
} from "./i18n";
import type {
  ActiveTab,
  DeleteReport,
  DiskAnalysisReport,
  DuplicateScanReport,
  LargeFileItem,
  QuickPath,
  ScanReport,
} from "./types";

interface PendingDelete {
  scope: "analyzed" | "artifacts";
  paths: string[];
  totalBytes: number;
  permanent: boolean;
}

export function App() {
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const [locale, setLocaleState] = useState<Locale>(() => getStoredLocale());
  const [activeTab, setActiveTab] = useState<ActiveTab>("analyzer");

  const setLocale = useCallback((next: Locale) => {
    setLocaleState(next);
    setStoredLocale(next);
    document.documentElement.lang = next;
  }, []);

  const i18nValue = useMemo(
    () => ({
      locale,
      setLocale,
      t: createTranslator(locale),
    }),
    [locale, setLocale],
  );
  const [currentPath, setCurrentPath] = useState<string>("");
  const [quickPaths, setQuickPaths] = useState<QuickPath[]>([]);

  const [analysisReport, setAnalysisReport] =
    useState<DiskAnalysisReport | null>(null);
  const [analysisLoading, setAnalysisLoading] = useState(false);
  const [analysisError, setAnalysisError] = useState<string | null>(null);
  const [selectedAnalyzed, setSelectedAnalyzed] = useState<Set<string>>(
    new Set(),
  );

  const [includeSystem, setIncludeSystem] = useState(false);
  const [artifactReport, setArtifactReport] = useState<ScanReport | null>(null);
  const [artifactLoading, setArtifactLoading] = useState(false);
  const [artifactError, setArtifactError] = useState<string | null>(null);
  const [selectedArtifacts, setSelectedArtifacts] = useState<Set<string>>(
    new Set(),
  );

  const [minSizeMb, setMinSizeMb] = useState(100);
  const [largeFiles, setLargeFiles] = useState<LargeFileItem[]>([]);
  const [largeLoading, setLargeLoading] = useState(false);
  const [largeError, setLargeError] = useState<string | null>(null);
  const [selectedLargeFiles, setSelectedLargeFiles] = useState<Set<string>>(
    new Set(),
  );

  const [dupMinSizeMb, setDupMinSizeMb] = useState(1);
  const [dupReport, setDupReport] = useState<DuplicateScanReport | null>(null);
  const [dupLoading, setDupLoading] = useState(false);
  const [dupError, setDupError] = useState<string | null>(null);
  const [selectedDuplicates, setSelectedDuplicates] = useState<Set<string>>(
    new Set(),
  );

  const [pendingDelete, setPendingDelete] = useState<PendingDelete | null>(null);
  const [isDeleting, setIsDeleting] = useState(false);
  const [lastDeleteReport, setLastDeleteReport] = useState<DeleteReport | null>(
    null,
  );
  const scanSeqRef = useRef(0);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    getDefaultPath()
      .then((path) => setCurrentPath(path))
      .catch(() => setCurrentPath("."));
    getQuickPaths()
      .then((items) => setQuickPaths(items))
      .catch(() => setQuickPaths([]));
  }, []);

  const runAnalysis = useCallback(async (path: string) => {
    if (!path) return;
    const seq = ++scanSeqRef.current;
    setAnalysisLoading(true);
    setAnalysisError(null);
    try {
      const report = await analyzeDir(path);
      if (report && seq === scanSeqRef.current) {
        setAnalysisReport(report);
        setSelectedAnalyzed(new Set());
      }
    } catch (err) {
      if (seq === scanSeqRef.current) {
        setAnalysisError(String(err));
      }
    } finally {
      if (seq === scanSeqRef.current) {
        setAnalysisLoading(false);
      }
    }
  }, []);

  const runArtifactScan = useCallback(
    async (path: string, withSystem: boolean) => {
      if (!path) return;
      const seq = ++scanSeqRef.current;
      setArtifactLoading(true);
      setArtifactError(null);
      try {
        const report = await scanArtifacts(path, withSystem, null);
        if (report && seq === scanSeqRef.current) {
          setArtifactReport(report);
          setSelectedArtifacts(new Set());
        }
      } catch (err) {
        if (seq === scanSeqRef.current) {
          setArtifactError(String(err));
        }
      } finally {
        if (seq === scanSeqRef.current) {
          setArtifactLoading(false);
        }
      }
    },
    [],
  );

  const runLargeFileScan = useCallback(async (path: string, mb: number) => {
    if (!path) return;
    const seq = ++scanSeqRef.current;
    setLargeLoading(true);
    setLargeError(null);
    try {
      const items = await scanLargeFiles(path, mb);
      if (items && seq === scanSeqRef.current) {
        setLargeFiles(items);
        setSelectedLargeFiles(new Set());
      }
    } catch (err) {
      if (seq === scanSeqRef.current) {
        setLargeError(String(err));
      }
    } finally {
      if (seq === scanSeqRef.current) {
        setLargeLoading(false);
      }
    }
  }, []);

  const runDuplicateScan = useCallback(async (path: string, mb: number) => {
    if (!path) return;
    const seq = ++scanSeqRef.current;
    setDupLoading(true);
    setDupError(null);
    try {
      const report = await scanDuplicates(path, mb);
      if (report && seq === scanSeqRef.current) {
        setDupReport(report);
        setSelectedDuplicates(new Set());
      }
    } catch (err) {
      if (seq === scanSeqRef.current) {
        setDupError(String(err));
      }
    } finally {
      if (seq === scanSeqRef.current) {
        setDupLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    if (!currentPath || activeTab === "settings") return;
    if (activeTab === "analyzer") {
      void runAnalysis(currentPath);
    } else if (activeTab === "quick-clean") {
      void runArtifactScan(currentPath, includeSystem);
    } else if (activeTab === "large-files") {
      void runLargeFileScan(currentPath, minSizeMb);
    } else {
      void runDuplicateScan(currentPath, dupMinSizeMb);
    }
  }, [
    activeTab,
    currentPath,
    includeSystem,
    minSizeMb,
    dupMinSizeMb,
    runAnalysis,
    runArtifactScan,
    runLargeFileScan,
    runDuplicateScan,
  ]);

  const handlePickFolder = async () => {
    const selected = await pickDirectory(currentPath || undefined);
    if (selected) {
      setCurrentPath(selected);
    }
  };

  const handleRefresh = () => {
    if (!currentPath || activeTab === "settings") return;
    if (activeTab === "analyzer") void runAnalysis(currentPath);
    else if (activeTab === "quick-clean")
      void runArtifactScan(currentPath, includeSystem);
    else if (activeTab === "large-files")
      void runLargeFileScan(currentPath, minSizeMb);
    else void runDuplicateScan(currentPath, dupMinSizeMb);
  };

  const handleCancelScan = () => {
    scanSeqRef.current += 1;
    setAnalysisLoading(false);
    setArtifactLoading(false);
    setLargeLoading(false);
    setDupLoading(false);
    void cancelScan();
  };

  const toggleAllVisible = (
    setter: React.Dispatch<React.SetStateAction<Set<string>>>,
    visiblePaths: string[],
  ) => {
    setter((prev) => {
      const allVisibleSelected =
        visiblePaths.length > 0 && visiblePaths.every((p) => prev.has(p));
      const next = new Set(prev);
      if (allVisibleSelected) {
        for (const p of visiblePaths) next.delete(p);
      } else {
        for (const p of visiblePaths) next.add(p);
      }
      return next;
    });
  };

  const handleRevealInExplorer = async (path: string) => {
    try {
      await revealInExplorer(path);
    } catch (err) {
      setAnalysisError(String(err));
    }
  };

  const toggleInSet = (
    setter: React.Dispatch<React.SetStateAction<Set<string>>>,
    path: string,
  ) => {
    setter((prev) => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };

  const openDeleteModal = (permanent: boolean) => {
    if (activeTab === "analyzer") {
      const items = (analysisReport?.entries ?? []).filter((entry) =>
        selectedAnalyzed.has(entry.path),
      );
      if (items.length === 0) return;
      setPendingDelete({
        scope: "analyzed",
        paths: items.map((i) => i.path),
        totalBytes: items.reduce((sum, i) => sum + i.size_bytes, 0),
        permanent,
      });
    } else if (activeTab === "quick-clean") {
      const items = (artifactReport?.items ?? []).filter((item) =>
        selectedArtifacts.has(item.path),
      );
      if (items.length === 0) return;
      setPendingDelete({
        scope: "artifacts",
        paths: items.map((i) => i.path),
        totalBytes: items.reduce((sum, i) => sum + i.size_bytes, 0),
        permanent,
      });
    } else if (activeTab === "large-files") {
      const items = largeFiles.filter((item) =>
        selectedLargeFiles.has(item.path),
      );
      if (items.length === 0) return;
      setPendingDelete({
        scope: "artifacts",
        paths: items.map((i) => i.path),
        totalBytes: items.reduce((sum, i) => sum + i.size_bytes, 0),
        permanent,
      });
    } else if (activeTab === "duplicates") {
      const paths: string[] = [];
      let totalBytes = 0;
      for (const group of dupReport?.groups ?? []) {
        for (const file of group.files) {
          if (selectedDuplicates.has(file.path)) {
            paths.push(file.path);
            totalBytes += group.file_size;
          }
        }
      }
      if (paths.length === 0) return;
      setPendingDelete({
        scope: "analyzed",
        paths,
        totalBytes,
        permanent,
      });
    }
  };

  const confirmDelete = async () => {
    if (!pendingDelete) return;
    setIsDeleting(true);
    try {
      const report =
        pendingDelete.scope === "analyzed"
          ? await deleteAnalyzedPaths(
              pendingDelete.paths,
              pendingDelete.permanent,
            )
          : await deletePaths(pendingDelete.paths, pendingDelete.permanent);
      setLastDeleteReport(report);
      const scope = pendingDelete.scope;
      setPendingDelete(null);
      if (activeTab === "duplicates") {
        await runDuplicateScan(currentPath, dupMinSizeMb);
      } else if (scope === "analyzed") {
        await runAnalysis(currentPath);
      } else if (activeTab === "quick-clean") {
        await runArtifactScan(currentPath, includeSystem);
      } else if (activeTab === "large-files") {
        await runLargeFileScan(currentPath, minSizeMb);
      }
    } catch (err) {
      setLastDeleteReport({
        mode: pendingDelete.permanent ? "Permanent" : "Trash",
        deleted_items: [],
        failed_items: [
          { path: pendingDelete.paths[0] ?? "", reason: String(err) },
        ],
        reclaimed_bytes: 0,
      });
      setPendingDelete(null);
    } finally {
      setIsDeleting(false);
    }
  };

  const isScanning =
    analysisLoading || artifactLoading || largeLoading || dupLoading;

  return (
    <I18nContext.Provider value={i18nValue}>
      <div
        className="flex h-screen w-screen overflow-hidden"
        style={{ background: "var(--bg)", color: "var(--text)" }}
      >
        <Sidebar
          activeTab={activeTab}
          currentPath={currentPath}
          quickPaths={quickPaths}
          onSelectTab={setActiveTab}
          onSelectPath={(path) => {
            setCurrentPath(path);
            if (activeTab === "settings") setActiveTab("analyzer");
          }}
        />

      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar
          currentPath={currentPath}
          isScanning={isScanning}
          theme={theme}
          onPickFolder={handlePickFolder}
          onRefresh={handleRefresh}
          onCancel={handleCancelScan}
          onToggleTheme={() =>
            setTheme((prev) => (prev === "dark" ? "light" : "dark"))
          }
        />

        {lastDeleteReport && (
          <DeleteResultBanner
            report={lastDeleteReport}
            onDismiss={() => setLastDeleteReport(null)}
          />
        )}

        <main className="min-h-0 flex-1">
          {activeTab === "analyzer" && (
            <DiskAnalyzerView
              report={analysisReport}
              loading={analysisLoading}
              error={analysisError}
              selected={selectedAnalyzed}
              onNavigate={(path) => setCurrentPath(path)}
              onToggleItem={(path) => toggleInSet(setSelectedAnalyzed, path)}
              onToggleAll={(visiblePaths) =>
                toggleAllVisible(setSelectedAnalyzed, visiblePaths)
              }
              onRevealInExplorer={(path) => void handleRevealInExplorer(path)}
              onQuickTrash={(path, sizeBytes) =>
                setPendingDelete({
                  scope: "analyzed",
                  paths: [path],
                  totalBytes: sizeBytes,
                  permanent: false,
                })
              }
              onRequestDelete={openDeleteModal}
            />
          )}

          {activeTab === "quick-clean" && (
            <QuickCleanView
              report={artifactReport}
              loading={artifactLoading}
              error={artifactError}
              includeSystem={includeSystem}
              selected={selectedArtifacts}
              onToggleSystem={() => setIncludeSystem((v) => !v)}
              onToggleItem={(path) => toggleInSet(setSelectedArtifacts, path)}
              onToggleAll={(visiblePaths) =>
                toggleAllVisible(setSelectedArtifacts, visiblePaths)
              }
              onRequestDelete={openDeleteModal}
            />
          )}

          {activeTab === "large-files" && (
            <LargeFilesView
              items={largeFiles}
              loading={largeLoading}
              error={largeError}
              minSizeMb={minSizeMb}
              selected={selectedLargeFiles}
              onChangeThreshold={setMinSizeMb}
              onToggleItem={(path) => toggleInSet(setSelectedLargeFiles, path)}
              onToggleAll={(visiblePaths) =>
                toggleAllVisible(setSelectedLargeFiles, visiblePaths)
              }
              onRequestDelete={openDeleteModal}
            />
          )}

          {activeTab === "duplicates" && (
            <DuplicatesView
              report={dupReport}
              loading={dupLoading}
              error={dupError}
              minSizeMb={dupMinSizeMb}
              selected={selectedDuplicates}
              onChangeThreshold={setDupMinSizeMb}
              onToggleItem={(path) => toggleInSet(setSelectedDuplicates, path)}
              onAutoSelectCopies={(paths) =>
                setSelectedDuplicates(new Set(paths))
              }
              onRevealInExplorer={(path) => void handleRevealInExplorer(path)}
              onRequestDelete={openDeleteModal}
            />
          )}

          {activeTab === "settings" && (
            <SettingsView theme={theme} onChangeTheme={setTheme} />
          )}
        </main>
      </div>

      {pendingDelete && (
        <ConfirmDeleteModal
          count={pendingDelete.paths.length}
          totalBytes={pendingDelete.totalBytes}
          permanent={pendingDelete.permanent}
          isDeleting={isDeleting}
          onCancel={() => setPendingDelete(null)}
          onConfirm={() => void confirmDelete()}
        />
      )}
      </div>
    </I18nContext.Provider>
  );
}
export default App;
