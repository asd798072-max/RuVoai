# RuVoai

RuVoai is a Rust-based 3D modeling and sculpting studio derived from RuForma Studio.

## Project status

The upstream application source and assets have been imported. RuVoai-specific improvements are being developed directly on the `main` branch. Changes are being validated incrementally; a successful source import does not by itself mean every platform build is ready.

The core application baseline is pinned to RuForma Studio `v1.0.34`; the product name and Android application identity are RuVoai.

## Studio capabilities

The application includes mesh editing and modifiers, organic sculpt brushes, procedural materials, UV operations, rigging and skinning, keyframe animation, timeline playback, scene lighting, camera tools, and an AI-assisted MCP workflow. The dedicated MCP endpoints include sculpt, rig, texture, and animate; build and Python remain available for larger multi-step work. These systems are being validated through automated tests before a consolidated Android release.

## AI integration (MCP)

RuVoai includes an MCP bridge implementation:

- The Rust application connects outward to an MCP Worker over a secure WebSocket.
- The Worker exposes the project tools to compatible AI clients.
- The application asks for approval before executing a newly connected AI's requests.
- The AI can inspect and modify the open 3D scene through the tool dispatcher.

The Worker implementation and deployment guide are in [mcp/](mcp/). A Worker must be deployed to an account you control and configured in the app before an external AI can connect. Keep the generated connection link private: it grants access to the currently open project.

## Upstream attribution and license

- Upstream project: https://github.com/imnotnathan99-dev/RuForma-Studio
- Upstream license: GNU General Public License v3.0 (GPL-3.0-only)
- This repository is a derivative. Preserve original copyright and license notices.
- RuVoai-specific changes are documented in the commit history.

See [LICENSE](LICENSE).

## Sculpt workflow validation

The sculpt workspace exposes the full brush set, symmetry, adjustable radius and strength, mask inversion and clearing, and mesh-density readouts. Clearing a mask invalidates the viewport cache immediately; mesh topology changes clear stale mask data. Rust tests cover mask inversion and cache revision updates.
