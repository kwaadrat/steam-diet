import asyncio
import json
import os
import decky


class Plugin:
    def _bin_path(self) -> str:
        return os.path.join(decky.DECKY_PLUGIN_DIR, "bin", "steam-diet")

    def _env(self) -> dict:
        env = os.environ.copy()
        env["HOME"] = decky.DECKY_USER_HOME
        return env

    async def _run_cli(self, *args: str) -> tuple[int, str, str]:
        proc = await asyncio.create_subprocess_exec(
            self._bin_path(),
            *args,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
            env=self._env(),
        )
        stdout, stderr = await proc.communicate()
        return (
            proc.returncode or 0,
            stdout.decode("utf-8", errors="replace"),
            stderr.decode("utf-8", errors="replace"),
        )

    async def scan_orphans(self) -> dict:
        code, out, err = await self._run_cli("--json")
        if code != 0:
            decky.logger.error(f"steam-diet scan failed ({code}): {err}")
            return {"error": err.strip() or "scan failed", "reclaimable_bytes": 0, "entries": []}
        try:
            return json.loads(out)
        except json.JSONDecodeError as exc:
            decky.logger.error(f"steam-diet JSON decode error: {exc}")
            return {"error": str(exc), "reclaimable_bytes": 0, "entries": []}

    async def clean_orphans(self, appids: list[int] | None = None) -> dict:
        args = ["--clean", "--yes"]
        if appids:
            cleaned = ",".join(str(int(a)) for a in appids if int(a) > 0)
            if not cleaned:
                return {"ok": False, "message": "no valid appids selected"}
            args.extend(["--appids", cleaned])
        code, out, err = await self._run_cli(*args)
        if code != 0:
            decky.logger.error(f"steam-diet clean failed ({code}): {err}")
            return {"ok": False, "message": err.strip() or "clean failed"}
        scan = await self.scan_orphans()
        return {"ok": True, "message": out.strip(), "scan": scan}

    async def _main(self):
        decky.logger.info("Steam Diet plugin loaded")

    async def _unload(self):
        decky.logger.info("Steam Diet plugin unloaded")
