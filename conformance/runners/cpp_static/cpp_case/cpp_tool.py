# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CppTool: builds a CMake project, and gives the path of its program."""

import os
import subprocess


# cup: allow-plain the edge to cmake, for the steps of this runner
class CppTool:
    def build(self, source, build, target, build_type):
        self.run("cmake", "-S", str(source), "-B", str(build), f"-DCMAKE_BUILD_TYPE={build_type}")
        self.run("cmake", "--build", str(build), "--config", build_type, "--target", target, "--parallel")
        name = target + ".exe" if os.name == "nt" else target
        return next(path for path in (build / name, build / build_type / name) if path.exists())

    def run(self, *command) -> str:
        done = subprocess.run(command, capture_output=True, encoding="utf-8", timeout=600)
        if done.returncode != 0:
            # A compiler of C++ says what is wrong first.
            said = [line for line in (done.stdout + done.stderr).splitlines() if "error" in line]
            raise RuntimeError(f"{command[0]} failed:\n" + "\n".join(said)[:3000] + "\n" + done.stderr[-1000:])
        return done.stdout
