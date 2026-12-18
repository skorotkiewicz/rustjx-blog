"""Package the native build and verify it serves pages without the source tree."""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from urllib.request import ProxyHandler, build_opener


def smoke_test(executable: Path) -> None:
    env = dict(os.environ, RUSTJX_ADDR="127.0.0.1:0", BLOG_DATA_DIR="data", BLOG_SEED="1")
    env.pop("RUSTJX_PUBLIC_URL", None)
    env.pop("BLOG_EDITOR_PASSWORD", None)
    http = build_opener(ProxyHandler({}))
    log_path = executable.parent / "server.log"
    with log_path.open("wb") as log:
        server = subprocess.Popen([executable], cwd=executable.parent, env=env,
                                  stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline and server.poll() is None:
                match = re.search(rb"\(listening on (127\.0\.0\.1:\d+)\)", log_path.read_bytes())
                if match is not None:
                    break
                time.sleep(0.1)
            else:
                raise RuntimeError("The packaged server did not start")

            origin = "http://" + match[1].decode("ascii")
            with http.open(origin + "/", timeout=10) as response:
                html = response.read().decode("utf-8")
            if "The quiet work of paying attention" not in html:
                raise RuntimeError("The server did not render the seeded homepage")
            for ext in ("css", "js"):
                asset = re.search(rf'(/assets/rustjx-v1-[0-9a-f]+\.{ext})\b', html)
                if asset is None:
                    raise RuntimeError(f"Missing {ext} asset link")
                with http.open(origin + asset[1], timeout=10) as response:
                    if not response.read(1):
                        raise RuntimeError(f"The embedded {ext} asset was empty")
        except Exception:
            print(log_path.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
            raise
        finally:
            if server.poll() is None:
                server.terminate()
                try:
                    server.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait()


def main(target: str) -> None:
    windows = target.endswith("-windows-msvc")
    name = "rustjx-blog.exe" if windows else "rustjx-blog"
    build = Path("target", target, "release").resolve()
    repo = Path(__file__).resolve().parents[2]
    output = Path("release-assets")
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        staging = Path(temp)
        shutil.copy2(build / name, staging / name)
        shutil.copyfile(repo / "LICENSE", staging / "LICENSE")
        if target.endswith("-linux-gnu"):
            for template in ("rustjx-blog.service", "rustjx-blog.env.example"):
                shutil.copyfile(repo / "examples" / "systemd" / template, staging / template)
        archive = shutil.make_archive(str(output / f"rustjx-blog-{target}"),
                                      "zip" if windows else "gztar", root_dir=staging)
    with tempfile.TemporaryDirectory() as temp:
        shutil.unpack_archive(archive, temp)
        smoke_test(Path(temp).resolve() / name)
    print(f"Verified {archive}")


if __name__ == "__main__":
    main(sys.argv[1])
