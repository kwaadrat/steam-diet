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
import { FaBroom, FaHdd } from "react-icons/fa";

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

  const handleClean = () => {
    if (!scan || scan.entries.length === 0) return;
    showModal(
      <ConfirmModal
        strTitle="Clean Orphaned Caches?"
        strDescription={`Delete ${scan.entries.length} orphaned compatdata/shadercache directories (${formatBytes(scan.reclaimable_bytes)})? Games without Steam Cloud may store local saves in compatdata.`}
        strOKButtonText="Clean"
        strCancelButtonText="Cancel"
        onOK={async () => {
          setBusy(true);
          try {
            const res = await cleanOrphans();
            if (res.scan) setScan(res.scan);
            toaster.toast({
              title: "Steam Diet",
              body: res.message || "Cleanup finished",
            });
          } finally {
            setBusy(false);
          }
        }}
      />
    );
  };

  const entries = scan?.entries ?? [];
  const reclaimable = scan?.reclaimable_bytes ?? 0;

  return (
    <PanelSection title="Orphaned Proton & Shaders">
      <PanelSectionRow>
        <div style={{ display: "flex", justifyContent: "space-between", width: "100%" }}>
          <span>Reclaimable</span>
          <strong>{busy && !scan ? "Scanning..." : formatBytes(reclaimable)}</strong>
        </div>
      </PanelSectionRow>

      <PanelSectionRow>
        <ButtonItem layout="below" disabled={busy} onClick={refresh}>
          {busy ? "Scanning..." : "Rescan Libraries"}
        </ButtonItem>
      </PanelSectionRow>

      <PanelSectionRow>
        <ButtonItem
          layout="below"
          disabled={busy || entries.length === 0}
          onClick={handleClean}
        >
          <span style={{ display: "inline-flex", alignItems: "center", gap: "6px" }}>
            <FaBroom /> Clean {entries.length} Orphans
          </span>
        </ButtonItem>
      </PanelSectionRow>

      {scan?.error && (
        <PanelSectionRow>
          <div style={{ color: "#f87171", fontSize: "12px" }}>{scan.error}</div>
        </PanelSectionRow>
      )}

      {entries.slice(0, 12).map((e) => (
        <PanelSectionRow key={`${e.kind}-${e.appid}`}>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              width: "100%",
              fontSize: "12px",
            }}
          >
            <span>
              {e.appid} ({e.kind})
            </span>
            <span>{formatBytes(e.bytes)}</span>
          </div>
        </PanelSectionRow>
      ))}
    </PanelSection>
  );
}

export default definePlugin(() => ({
  name: "Steam Diet",
  titleView: <div className={staticClasses.Title}>Steam Diet</div>,
  content: <Content />,
  icon: <FaHdd />,
  onDismount() {},
}));
