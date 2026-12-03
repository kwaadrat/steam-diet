import {
  ButtonItem,
  ConfirmModal,
  PanelSection,
  PanelSectionRow,
  showModal,
  staticClasses,
} from "@decky/ui";
import { callable, definePlugin, toaster } from "@decky/api";
import { useEffect, useState } from "react";
import { FaBroom, FaCheckCircle, FaHdd, FaSyncAlt } from "react-icons/fa";

interface CacheEntry {
  appid: number;
  kind: string;
  orphaned: boolean;
  protected?: boolean;
  bytes: number;
  name: string;
  path: string;
}

interface ScanResult {
  error?: string;
  total_bytes?: number;
  active_bytes?: number;
  protected_bytes?: number;
  total_entries?: number;
  orphan_count?: number;
  reclaimable_bytes: number;
  entries: CacheEntry[];
}

interface CleanResult {
  ok: boolean;
  message: string;
  scan?: ScanResult;
}

const scanOrphans = callable<[], ScanResult>("scan_orphans");
const cleanOrphans = callable<[appids: number[]], CleanResult>("clean_orphans");

function formatBytes(bytes: number): string {
  const gb = 1024 * 1024 * 1024;
  const mb = 1024 * 1024;
  if (bytes >= gb) return `${(bytes / gb).toFixed(2)} GB`;
  if (bytes >= mb) return `${(bytes / mb).toFixed(1)} MB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${bytes} B`;
}

function pct(part: number, total: number): string {
  if (total <= 0 || part <= 0) return "0%";
  const p = (part / total) * 100;
  return `${Math.max(p, 2).toFixed(1)}%`;
}

function Content() {
  const [scan, setScan] = useState<ScanResult | null>(null);
  const [busy, setBusy] = useState<boolean>(false);

  const refresh = async () => {
    setBusy(true);
    try {
      const res = await scanOrphans();
      setScan(res);
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    refresh();
  }, []);

  const allEntries = scan?.entries ?? [];
  const orphans = allEntries.filter((e) => e.orphaned);
  const reclaimable = scan?.reclaimable_bytes ?? 0;
  const totalBytes = scan?.total_bytes ?? 0;
  const activeBytes = scan?.active_bytes ?? 0;
  const protectedBytes = scan?.protected_bytes ?? 0;
  const totalEntries = scan?.total_entries ?? allEntries.length;

  const compatBytes = orphans
    .filter((e) => e.kind === "compatdata")
    .reduce((acc, e) => acc + e.bytes, 0);
  const shaderBytes = orphans
    .filter((e) => e.kind === "shadercache")
    .reduce((acc, e) => acc + e.bytes, 0);

  const handleClean = () => {
    if (orphans.length === 0) return;
    showModal(
      <ConfirmModal
        strTitle={`Free ${formatBytes(reclaimable)}?`}
        strDescription={`Delete ${orphans.length} orphaned directories (${formatBytes(compatBytes)} Proton compatdata + ${formatBytes(shaderBytes)} shader cache)?\n\nActive games, Steam Runtimes, and Non-Steam shortcuts stay untouched. Games without Steam Cloud may store local saves in compatdata.`}
        strOKButtonText={`Free ${formatBytes(reclaimable)}`}
        strCancelButtonText="Cancel"
        onOK={async () => {
          setBusy(true);
          try {
            const targetIds = Array.from(new Set(orphans.map((e) => e.appid)));
            const res = await cleanOrphans(targetIds);
            if (res.scan) setScan(res.scan);
            toaster.toast({
              title: "Steam Diet",
              body: res.message || `Freed ${formatBytes(reclaimable)}`,
            });
          } finally {
            setBusy(false);
          }
        }}
      />
    );
  };

  return (
    <>
      <PanelSection title="Other Storage Breakdown">
        <PanelSectionRow>
          <div
            style={{
              background: "rgba(255,255,255,0.06)",
              borderRadius: "8px",
              padding: "10px 12px",
              width: "100%",
            }}
          >
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline" }}>
              <span style={{ fontSize: "11px", color: "#94a3b8", textTransform: "uppercase" }}>
                Reclaimable Junk
              </span>
              <span style={{ fontSize: "11px", color: "#94a3b8" }}>
                {totalEntries > 0 ? `${formatBytes(totalBytes)} total` : ""}
              </span>
            </div>

            <div
              style={{
                fontSize: "24px",
                fontWeight: 700,
                color: reclaimable > 0 ? "#facc15" : "#4ade80",
                marginTop: "2px",
              }}
            >
              {busy && !scan ? "Scanning..." : formatBytes(reclaimable)}
            </div>

            {/* SteamOS-style storage bar */}
            <div
              style={{
                display: "flex",
                height: "10px",
                width: "100%",
                borderRadius: "5px",
                overflow: "hidden",
                background: "#1e293b",
                marginTop: "8px",
              }}
            >
              <div style={{ width: pct(activeBytes, totalBytes), background: "#3b82f6" }} />
              <div style={{ width: pct(protectedBytes, totalBytes), background: "#a855f7" }} />
              <div style={{ width: pct(reclaimable, totalBytes), background: "#facc15" }} />
            </div>

            {/* Legend */}
            <div
              style={{
                display: "flex",
                justifyContent: "space-between",
                fontSize: "10px",
                color: "#cbd5e1",
                marginTop: "6px",
                gap: "4px",
                flexWrap: "wrap",
              }}
            >
              <span>
                <span style={{ color: "#3b82f6" }}>■</span> Active {formatBytes(activeBytes)}
              </span>
              <span>
                <span style={{ color: "#a855f7" }}>■</span> Protected {formatBytes(protectedBytes)}
              </span>
              <span>
                <span style={{ color: "#facc15" }}>■</span> Junk {formatBytes(reclaimable)}
              </span>
            </div>
          </div>
        </PanelSectionRow>

        <PanelSectionRow>
          <ButtonItem
            layout="below"
            disabled={busy || orphans.length === 0}
            onClick={handleClean}
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: "8px" }}>
              {orphans.length > 0 ? <FaBroom /> : <FaCheckCircle />}
              {orphans.length > 0
                ? `Free ${formatBytes(reclaimable)} (${orphans.length} orphans)`
                : "No Orphaned Junk Found"}
            </span>
          </ButtonItem>
        </PanelSectionRow>

        <PanelSectionRow>
          <ButtonItem layout="below" disabled={busy} onClick={refresh}>
            <span style={{ display: "inline-flex", alignItems: "center", gap: "8px" }}>
              <FaSyncAlt /> {busy ? "Scanning..." : "Rescan Libraries"}
            </span>
          </ButtonItem>
        </PanelSectionRow>

        {scan?.error && (
          <PanelSectionRow>
            <div style={{ color: "#f87171", fontSize: "12px" }}>{scan.error}</div>
          </PanelSectionRow>
        )}
      </PanelSection>

      {orphans.length > 0 && (
        <PanelSection title={`Orphaned Junk (${orphans.length})`}>
          {orphans.map((e) => (
            <PanelSectionRow key={`orphan-${e.kind}-${e.appid}`}>
              <div style={{ width: "100%", fontSize: "12px" }}>
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                    width: "100%",
                  }}
                >
                  <span>
                    AppID {e.appid} <span style={{ color: "#94a3b8" }}>({e.kind})</span>
                  </span>
                  <strong style={{ color: "#facc15" }}>{formatBytes(e.bytes)}</strong>
                </div>
                <div
                  style={{
                    fontSize: "10px",
                    color: "#94a3b8",
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    whiteSpace: "nowrap",
                  }}
                >
                  {e.path}
                </div>
              </div>
            </PanelSectionRow>
          ))}
        </PanelSection>
      )}

      {allEntries.length > 0 && (
        <PanelSection title="Largest Caches">
          {allEntries.slice(0, 8).map((e) => (
            <PanelSectionRow key={`top-${e.kind}-${e.appid}`}>
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  width: "100%",
                  fontSize: "11px",
                  gap: "6px",
                }}
              >
                <span
                  style={{
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    whiteSpace: "nowrap",
                    maxWidth: "175px",
                  }}
                >
                  {e.name}
                </span>
                <span style={{ color: e.orphaned ? "#facc15" : "#94a3b8", flexShrink: 0 }}>
                  {formatBytes(e.bytes)}
                </span>
              </div>
            </PanelSectionRow>
          ))}
        </PanelSection>
      )}
    </>
  );
}

export default definePlugin(() => ({
  name: "Steam Diet",
  titleView: <div className={staticClasses.Title}>Steam Diet</div>,
  content: <Content />,
  icon: <FaHdd />,
  onDismount() {},
}));
