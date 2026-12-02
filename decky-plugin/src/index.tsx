import {
  ButtonItem,
  ConfirmModal,
  Field,
  PanelSection,
  PanelSectionRow,
  showModal,
  staticClasses,
} from "@decky/ui";
import { callable, definePlugin, toaster } from "@decky/api";
import { useEffect, useState } from "react";
import { FaBroom, FaCheckCircle, FaHdd, FaSyncAlt } from "react-icons/fa";

interface OrphanEntry {
  appid: number;
  kind: string;
  orphaned: boolean;
  bytes: number;
  name: string;
  path: string;
}

interface ScanResult {
  error?: string;
  total_bytes?: number;
  total_entries?: number;
  orphan_count?: number;
  reclaimable_bytes: number;
  entries: OrphanEntry[];
}

interface CleanResult {
  ok: boolean;
  message: string;
  scan?: ScanResult;
}

const scanOrphans = callable<[], ScanResult>("scan_orphans");
const cleanOrphans = callable<[], CleanResult>("clean_orphans");

function formatBytes(bytes: number): string {
  const gb = 1024 * 1024 * 1024;
  const mb = 1024 * 1024;
  if (bytes >= gb) return `${(bytes / gb).toFixed(2)} GB`;
  if (bytes >= mb) return `${(bytes / mb).toFixed(1)} MB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${bytes} B`;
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

  const entries = scan?.entries ?? [];
  const reclaimable = scan?.reclaimable_bytes ?? 0;
  const totalBytes = scan?.total_bytes ?? 0;
  const totalEntries = scan?.total_entries ?? 0;

  const compatBytes = entries
    .filter((e) => e.kind === "compatdata")
    .reduce((acc, e) => acc + e.bytes, 0);
  const shaderBytes = entries
    .filter((e) => e.kind === "shadercache")
    .reduce((acc, e) => acc + e.bytes, 0);

  const handleClean = () => {
    if (entries.length === 0) return;
    showModal(
      <ConfirmModal
        strTitle={`Free ${formatBytes(reclaimable)}?`}
        strDescription={`This will permanently delete ${entries.length} orphaned directories (${formatBytes(compatBytes)} Proton compatdata + ${formatBytes(shaderBytes)} shader cache).\n\nActive games, Steam Runtimes, and Non-Steam shortcuts are untouched. Note: games without Steam Cloud may store local saves inside compatdata.`}
        strOKButtonText={`Clean ${formatBytes(reclaimable)}`}
        strCancelButtonText="Cancel"
        onOK={async () => {
          setBusy(true);
          try {
            const res = await cleanOrphans();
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
      <PanelSection title="Space Summary">
        <PanelSectionRow>
          <div
            style={{
              background: "rgba(255,255,255,0.05)",
              borderRadius: "6px",
              padding: "10px 12px",
              width: "100%",
            }}
          >
            <div style={{ fontSize: "11px", color: "#94a3b8", textTransform: "uppercase" }}>
              Space to Free
            </div>
            <div
              style={{
                fontSize: "22px",
                fontWeight: 700,
                color: reclaimable > 0 ? "#4ade80" : "#94a3b8",
                marginTop: "2px",
              }}
            >
              {busy && !scan ? "Scanning..." : formatBytes(reclaimable)}
            </div>
            <div style={{ fontSize: "11px", color: "#cbd5e1", marginTop: "4px" }}>
              {reclaimable > 0
                ? `${entries.length} orphan dirs (${formatBytes(compatBytes)} Proton · ${formatBytes(shaderBytes)} shaders)`
                : "Your Steam libraries are clean"}
            </div>
          </div>
        </PanelSectionRow>

        {totalEntries > 0 && (
          <PanelSectionRow>
            <Field label="Scanned total">{formatBytes(totalBytes)} ({totalEntries} dirs)</Field>
          </PanelSectionRow>
        )}

        <PanelSectionRow>
          <ButtonItem
            layout="below"
            disabled={busy || entries.length === 0}
            onClick={handleClean}
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: "8px" }}>
              {entries.length > 0 ? <FaBroom /> : <FaCheckCircle />}
              {entries.length > 0
                ? `Free ${formatBytes(reclaimable)} (${entries.length} dirs)`
                : "Nothing to Clean"}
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

      {entries.length > 0 && (
        <PanelSection title={`Orphaned Caches (${entries.length})`}>
          {entries.slice(0, 15).map((e) => (
            <PanelSectionRow key={`${e.kind}-${e.appid}`}>
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  width: "100%",
                  fontSize: "12px",
                  padding: "2px 0",
                }}
              >
                <div>
                  <span style={{ fontWeight: 600 }}>AppID {e.appid}</span>
                  <span
                    style={{
                      marginLeft: "6px",
                      fontSize: "10px",
                      padding: "1px 5px",
                      borderRadius: "4px",
                      background: e.kind === "compatdata" ? "#1e3a8a" : "#4c1d95",
                      color: "#e2e8f0",
                    }}
                  >
                    {e.kind}
                  </span>
                </div>
                <strong style={{ color: "#4ade80" }}>{formatBytes(e.bytes)}</strong>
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
