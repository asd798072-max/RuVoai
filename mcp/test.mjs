// Protocol test with a stand-in for the app. Start `npm run dev` first, then `npm test`.
import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StreamableHTTPClientTransport } from "@modelcontextprotocol/sdk/client/streamableHttp.js";
import WebSocket from "ws";

const base = process.env.URL ?? "http://localhost:8787";
const key = randomBytes(20).toString("hex");
const connect = async (k) => { const c = new Client({ name: "test", version: "1" }); await c.connect(new StreamableHTTPClientTransport(new URL(`${base}/mcp/${k}`))); return c; };
const app = (k, onAsk) => new Promise((ok, no) => { const w = new WebSocket(`${base.replace("http", "ws")}/app`, { headers: { Authorization: `Bearer ${k}` } }); w.on("open", () => ok(w)); w.on("error", no); w.on("message", (m) => { if (String(m) !== "pong") onAsk(JSON.parse(m), w); }); });

const c = await connect(key);
assert.deepEqual((await c.listTools()).tools.map((t) => t.name), ["list_objects","scene_stats","selected_objects","object_bounds","inspect_materials","inspect_modifiers","inspect_animation","inspect_lights","inspect_references","inspect_sounds","inspect_scene_health","set_transform","set_material","duplicate_object","delete_object","add_primitive","add_modifier","sculpt_mesh","texture_object","boolean_objects","edit_faces","add_light","inspect_visibility","inspect_object_links","inspect_mesh_components","inspect_scene_settings","rename_object","set_visibility","set_parent","add_effect","set_scene_lighting","add_text","inspect_active_object","inspect_effects","inspect_transforms","inspect_object_geometry","inspect_mesh_edges","inspect_scene_bounds","inspect_material_summary","inspect_animation_summary","inspect_selection_bounds","inspect_triangle_budget","move_object","rotate_object","scale_object","hide_object","show_object","apply_bevel","apply_subdivision","apply_mirror","apply_remesh","apply_smooth","inspect_mesh_uvs","inspect_mesh_creases","inspect_object_metadata","inspect_surface","inspect_scene_objects_by_type","inspect_asset_credits","inspect_scene_visibility","inspect_scene_materials","inspect_object_smoothness","inspect_mesh_degeneracy","inspect_mesh_vertex_density","inspect_modifier_estimate","set_smooth_shading","add_pipe","add_loft","add_sweep","add_mesh","add_outline","add_animation","add_texture_layer","set_object_color","set_object_roughness","set_object_metallic","set_object_glow","set_object_opacity"              ,"add_array_modifier","add_lathe","add_radial_array","add_screw","add_displace","add_decimate","add_wireframe","add_solidify","boolean_intersect","boolean_union","boolean_cut","face_subdivide","face_bevel","face_extrude","face_inset","inspect_object","mesh_topology","get_scene","python","how_to","proportions","blueprint","build","screenshot","capture_turntable","look_around","script","check_model","roblox_car","find_sounds","sound","record_video","add_reference","see_reference","library","undo","redo"]);
let r = await c.callTool({ name: "how_to", arguments: { topic: "vehicle" } });
assert.ok(!r.isError && r.content[0].text.includes("wheelbase"));
assert.ok((await c.callTool({ name: "how_to", arguments: { topic: "nope" } })).isError);
r = await c.callTool({ name: "get_scene", arguments: {} });
assert.ok(r.isError && r.content[0].text.includes("isn't connected"));

const w = await app(key, (q, w) => w.send(JSON.stringify({ id: q.id, ok: true, text: `${q.tool}:${JSON.stringify(q.args)}`, image: q.tool === "screenshot" ? "AAAA" : null })));
r = await c.callTool({ name: "build", arguments: { steps: [{ op: "add" }] } });
assert.equal(r.content[0].text, 'build:{"steps":[{"op":"add"}]}');
for (const [name, args] of [
  ["scene_stats", {}], ["selected_objects", {}], ["object_bounds", { name: "Cube" }],
  ["inspect_materials", { name: "Cube" }], ["inspect_modifiers", { name: "Cube" }],
  ["inspect_animation", {}], ["inspect_lights", {}], ["inspect_references", {}],
  ["inspect_sounds", {}], ["inspect_scene_health", {}],
  ["set_transform", { name: "Cube", position: [1, 2, 3] }],
  ["set_material", { name: "Cube", roughness: 0.5 }],
  ["duplicate_object", { name: "Cube" }], ["delete_object", { name: "Cube" }],
  ["add_primitive", { shape: "Cube" }], ["add_modifier", { name: "Cube", modifier: "Bevel" }],
  ["sculpt_mesh", { name: "Bust", shapes: [{ form: "Ball", at: [0, 0, 0], size: [1, 1, 1] }] }],
  ["texture_object", { name: "Cube", preset: "Concrete" }],
  ["boolean_objects", { object: "Cube", with: "Cutter", how: "subtract" }],
  ["edit_faces", { name: "Cube", side: "top", action: "extrude", amount: 0.2 }],
  ["add_light", { name: "Key", position: [0, 0, 3], light: "Point" }],
  ["inspect_visibility", {}], ["inspect_object_links", { name: "Cube" }],
  ["inspect_mesh_components", { name: "Cube" }], ["inspect_scene_settings", {}],
  ["rename_object", { name: "Cube", new_name: "Main Cube" }],
  ["set_visibility", { name: "Cube", visible: false }],
  ["set_parent", { name: "Wheel", parent: "Car" }],
  ["add_effect", { name: "Smoke", preset: "Smoke" }],
  ["set_scene_lighting", { time_of_day: 18, shadows: true }],
  ["add_text", { text: "RuVoai", size: [1, 1, 1] }],
  ["inspect_mesh_uvs", { name: "Cube" }], ["inspect_mesh_creases", { name: "Cube" }],
  ["inspect_object_metadata", { name: "Cube" }], ["inspect_surface", { name: "Cube" }],
  ["inspect_scene_objects_by_type", {}], ["inspect_asset_credits", {}],
  ["inspect_scene_visibility", {}], ["inspect_scene_materials", {}],
  ["inspect_object_smoothness", { name: "Cube" }], ["inspect_mesh_degeneracy", { name: "Cube" }],
  ["inspect_mesh_vertex_density", { name: "Cube" }], ["inspect_modifier_estimate", { name: "Cube" }],
  ["set_smooth_shading", { name: "Cube", smooth: true }],
  ["add_pipe", { name: "Pipe", vertices: [[0,0,0],[0,0,1]], radius: 0.1 }],
  ["add_loft", { name: "Body", sections: [{ at: [0,0,0], size: [1,1] }, { at: [0,0,1], size: [1,1] }] }],
  ["add_sweep", { name: "Rail", vertices: [[0,0,0],[0,0,1]], points: [[-0.1,-0.1],[0.1,-0.1],[0.1,0.1]] }],
  ["add_mesh", { name: "Triangle", vertices: [[0,0,0],[1,0,0],[0,1,0]], faces: [[0,1,2]] }],
  ["add_outline", { name: "Plate", points: [[0,0],[1,0],[1,1]], thickness: 0.1 }],
  ["add_animation", { name: "Cube", keys: [{ time: 0 }, { time: 1, move: [0,0,1] }] }],
  ["add_texture_layer", { name: "Cube", paint: [{ kind: "Noise", scale: [3,3] }] }],
  ["set_object_color", { name: "Cube", color: "#336699" }],
  ["set_object_roughness", { name: "Cube", roughness: 0.4 }],
  ["set_object_metallic", { name: "Cube", metallic: 0.8 }],
  ["set_object_glow", { name: "Cube", glow: 1.2 }],
  ["set_object_opacity", { name: "Cube", opacity: 0.7 }],
  ["add_array_modifier", { name: "Cube", count: 3, offset: [1,0,0], relative: true }],
  ["face_inset", { name: "Cube", side: "top", width: 0.1, depth: 0.2 }],
  ["face_extrude_individual", { name: "Cube", side: "top", distance: 0.1 }],
  ["face_poke", { name: "Cube", side: "top", offset: 0.05 }],
  ["face_fatten", { name: "Cube", side: "top", distance: 0.05 }],
  ["face_smooth", { name: "Cube", side: "top", factor: 0.5, iterations: 3 }],
  ["apply_cast", { name: "Cube", factor: 0.5 }],
  ["apply_skin", { name: "Cube", radius: 0.1, sides: 8, smooth: 1 }],
  ["apply_simple_deform", { name: "Cube", kind: "Twist", axis: 2, amount: 30 }],
  ["apply_triangulate", { name: "Cube" }],
  ["apply_weld", { name: "Cube", distance: 0.001 }],
  ["face_extrude", { name: "Cube", side: "top", distance: 0.25 }],
  ["face_bevel", { name: "Cube", side: "top", width: 0.05 }],
  ["face_subdivide", { name: "Cube", side: "top" }],
  ["boolean_cut", { object: "Cube", cutter: "Cutter" }],
  ["boolean_union", { object: "Cube", with: "Cutter" }],
  ["boolean_intersect", { object: "Cube", with: "Cutter" }],
  ["add_solidify", { name: "Cube", thickness: 0.1 }],
  ["add_wireframe", { name: "Cube", thickness: 0.05 }],
  ["add_decimate", { name: "Cube", ratio: 0.5 }],
  ["add_displace", { name: "Cube", strength: 0.1, scale: 1 }],
  ["add_screw", { name: "Cube", steps: 24, angle: 360, height: 0 }],
  ["add_radial_array", { name: "Cube", count: 8, axis: 2, angle: 360 }],
  ["add_lathe", { name: "Turned", profile: [[0,0],[0.5,0.2],[0.4,1]], segments: 24 }],
  ["inspect_active_object", {}], ["inspect_effects", {}],
  ["inspect_transforms", {}], ["inspect_object_geometry", { name: "Cube" }],
  ["inspect_mesh_edges", { name: "Cube" }], ["inspect_scene_bounds", {}],
  ["inspect_material_summary", {}], ["inspect_animation_summary", {}],
  ["inspect_selection_bounds", {}], ["inspect_triangle_budget", {}],
  ["move_object", { name: "Cube", position: [1, 0, 0] }],
  ["rotate_object", { name: "Cube", rotation: [0, 45, 0] }],
  ["scale_object", { name: "Cube", size: [2, 2, 2] }],
  ["hide_object", { name: "Cube" }], ["show_object", { name: "Cube" }],
  ["apply_bevel", { name: "Cube", width: 0.04, segments: 3 }],
  ["apply_subdivision", { name: "Cube", levels: 2 }],
  ["apply_mirror", { name: "Cube", axis: [true, false, false] }],
  ["apply_remesh", { name: "Cube", resolution: 0.08 }],
  ["apply_smooth", { name: "Cube", factor: 0.5, iterations: 3 }],
]) {
  const reply = await c.callTool({ name, arguments: args });
  assert.equal(reply.content[0].text, `${name}:${JSON.stringify(args)}`);
}
r = await c.callTool({ name: "screenshot", arguments: {} });
assert.equal(r.content[0].type, "image");
await Promise.all(Array.from({ length: 20 }, async (_, i) => assert.equal((await c.callTool({ name: "get_scene", arguments: { i } })).content[0].text, `get_scene:{"i":${i}}`)));

// A file reaches the app whole and in order, ahead of its request, and nothing but public https is fetched.
{
  const k = randomBytes(20).toString("hex"), pic = randomBytes(1_500_000);
  let got = Buffer.alloc(0), at;
  await app(k, (q, w) => { if (q.part) { at = q.id; got = Buffer.concat([got, Buffer.from(q.part, "base64")]); } else if (q.tool === "add_reference") w.send(JSON.stringify({ id: q.id, ok: at === q.id && got.equals(pic) && !q.args.data, text: q.args.name })); });
  const f = await connect(k);
  r = await f.callTool({ name: "add_reference", arguments: { data: `data:image/png;base64,${pic.toString("base64")}`, name: "Fox" } });
  assert.ok(!r.isError && r.content[0].text === "Fox");
  for (const url of ["http://example.com/a.png", "https://127.0.0.1/a.png", "https://[::1]/a.png", "https://localhost/a.png", "https://example.com:8443/a.png", "nope"]) assert.ok((await f.callTool({ name: "add_reference", arguments: { url } })).isError, url);
}

// The app hears who is connecting, and who each later call is from.
{
  const k = randomBytes(20).toString("hex"), seen = [];
  await app(k, (q, w) => { seen.push([q.tool, q.from]); w.send(JSON.stringify({ id: q.id, ok: true, text: "" })); });
  const n = new Client({ name: "Gemini é", version: "1" }); await n.connect(new StreamableHTTPClientTransport(new URL(`${base}/mcp/${k}`)));
  await n.callTool({ name: "undo", arguments: {} });
  assert.deepEqual(seen, [["connect", "Gemini é"], ["undo", "Gemini é"]]);
}

// Another key is another room.
const other = await connect(randomBytes(20).toString("hex"));
assert.ok((await other.callTool({ name: "get_scene", arguments: {} })).isError);

// The newest app takes over, and losing it mid-call reports straight away.
const closed = new Promise((ok) => w.on("close", ok));
await app(key, (_, w) => w.close());
await closed;
r = await c.callTool({ name: "get_scene", arguments: {} });
assert.ok(r.isError && r.content[0].text.includes("lost its connection"), r.content[0].text);

// On a phone, RuForma Studio drops out while the AI's app is in front. A request made then waits for it to come back.
const late = c.callTool({ name: "get_scene", arguments: {} });
await new Promise((ok) => setTimeout(ok, 1500));
await app(key, (q, w) => w.send(JSON.stringify({ id: q.id, ok: true, text: "back" })));
assert.equal((await late).content[0].text, "back");

await assert.rejects(c.callTool({ name: "format_disk", arguments: {} }));
for (const [path, init, want] of [["/mcp/short", { method: "POST" }, 404], ["/app", {}, 404], [`/mcp/${key}`, {}, 405], [`/mcp/${key}`, { method: "POST", body: "{" }, 400], ["/", {}, 200]]) assert.equal((await fetch(base + path, init)).status, want, path);
console.log("All MCP checks passed");
process.exit(0);
