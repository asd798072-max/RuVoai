// What a connected AI (ChatGPT, Claude, Gemini or any other MCP client) can do in RuVoai. The app checks every value again before using it.
import { GUIDES } from "./guides";

const vec = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 3, maxItems: 3, description: d });
const str = (d: string) => ({ type: "string", description: d });
const num = (d: string) => ({ type: "number", description: d });

const three = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 3, maxItems: 3, description: d });
const pair = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 2, maxItems: 2, description: d });
const layer = {
  type: "object",
  required: ["name"],
  additionalProperties: false,
  properties: {
    name: str("Name of the layer. Using the name of a layer the effect already has changes only the settings you give."),
    remove: { type: "boolean", description: "Take this layer out." },
    on: { type: "boolean" },
    look: { type: "string", enum: ["Soft", "Spark", "Smoke", "Flame", "Star", "Ring", "Square"], description: "What one particle looks like." },
    source: { type: "string", enum: ["Point", "Disc", "Ring", "Ball", "Box"], description: "The shape particles start from." },
    area: vec("Full width, depth and height of the source."),
    rate: num("Particles a second, nonstop. Up to 500. Set 0 for burst only."),
    burst: { type: "integer", description: "Particles let out all at once on every loop. Up to 1000." },
    delay: num("Seconds into the loop that the burst happens."),
    life: pair("Shortest and longest life in seconds."),
    speed: pair("Slowest and fastest start speed, in units a second."),
    spread: num("Degrees away from straight up: 0 is a beam, 180 is every direction."),
    gravity: num("Upward pull. -9.8 falls like water, a small positive value rises like heat."),
    drag: num("Slows particles down. 0 to 20."),
    swirl: num("Drifting and wandering. 0 to 50, usually below 3."),
    spin: num("Degrees a second."),
    stretch: num("Lengthens particles along their path, for sparks and rain. Usually 0 to 2."),
    size: three("Size at the start, middle and end of life."),
    colors: { type: "array", items: { type: "string" }, minItems: 3, maxItems: 3, description: "Hex colors at the start, middle and end of life." },
    opacity: three("Opacity at the start, middle and end of life, 0 to 1. Start and end at 0 to avoid popping."),
    glow: num("0 covers what is behind it, like smoke. 1 adds light, like fire and magic."),
    vary: num("0 to 1. How much hue differs between particles."),
  },
};

const whole = (d: string) => ({ type: "integer", description: d });
const yes = (d: string) => ({ type: "boolean", description: d });
const TEXTURES = ["Brick", "Stone wall", "Cobblestone", "Concrete", "Asphalt", "Planks", "Wood", "Bark", "Grass", "Dirt", "Sand", "Snow", "Rock", "Marble", "Tiles", "Roof tiles", "Brushed metal", "Rusty metal", "Metal plates", "Fabric", "Leather", "Scales", "Fur", "Water", "Lava", "Camo"];
const EFFECTS = ["Fire", "Smoke", "Explosion", "Sparks", "Magic", "Portal", "Aura", "Fountain", "Rain", "Snow", "Fireflies", "Confetti"];
const VIEWS = ["front", "front-right", "right", "back-right", "back", "back-left", "left", "front-left", "front-high", "right-high", "back-high", "left-high", "top", "low", "corner", "back corner"];
/** One lump of the mesh engine. */
const lump = {
  type: "object", additionalProperties: false,
  properties: {
    form: { type: "string", enum: ["Ball", "Limb", "Box", "Cylinder", "Ring"], description: "Limb runs from at to to, with a radius at each end. Ring is a doughnut lying flat." },
    how: { type: "string", enum: ["Add", "Cut", "Keep", "Paint"], description: "Add melts it on, Cut carves it out, Keep leaves only what is inside it. Paint changes nothing but the color inside it: bellies, socks, stripes, spots, lips, eye patches." },
    at: vec("Its center, or where a limb starts."), to: vec("Where a limb ends."),
    size: vec("Full width, depth and height of a Ball, Box or Cylinder."), rotation: vec("Degrees around x, y, z."),
    radius: num("Of a limb's start, or of a ring."), end_radius: num("Of a limb's end, or a ring's tube."),
    blend: num("How far this one melts into the rest. Leave out to use the step's blend, 0 for a crisp edge."),
    round: num("Rounds the edges of a Box or Cylinder."), mirror: yes("Also make it on the other side of x = 0."),
    color: str("Hex color. Colors run softly into each other over one skin. Up to 10 in one sculpt."), fur: num("Length of the fur here, times the step's fur. 0 for noses, pads and lips, 0.4 for faces and legs, 1.5 for manes and tails."),
  },
};
const section = { type: "object", required: ["at", "size"], additionalProperties: false, properties: { at: vec("Middle of this cross section."), size: pair("Its full width and height."), round: num("0 is a square, 1 an oval, in between a rounded box."), turn: num("Degrees turned about the way the body runs.") } };
const paint = {
  type: "object", required: ["kind"], additionalProperties: false,
  properties: {
    kind: { type: "string", enum: ["Noise", "Grain", "Cells", "Cracks", "Bricks", "BrickTone", "Tiles", "TileTone", "Stripes", "Dots", "Speckle", "Weave", "Scales", "Rings", "Veins", "Fill"], description: "Noise is clouds. Grain is long fibres. Cells gives each stone its own tone and Cracks draws the gaps between them; Bricks and BrickTone, and Tiles and TileTone, pair up the same way with the same scale and seed." },
    color: str("Hex color."), scale: pair("Repeats across and up, 1 to 64."), opacity: num("0 to 1."), cover: num("0 to 1, how much of the surface it covers."), sharp: num("0 is a soft edge, 1 a hard one."), warp: num("0 to 1, how much it wobbles."), height: num("Lit as if raised above 0 or sunken below, about -2 to 2."), seed: whole("Another number gives another layout."),
  },
};

const step = {
  type: "object",
  required: ["op"],
  additionalProperties: false,
  properties: {
    op: {
      type: "string",
      enum: ["mesh", "outline", "lathe", "pipe", "add", "text", "edit", "faces", "modifier", "boolean", "duplicate", "delete", "sculpt", "loft", "sweep", "along", "scatter", "texture", "effect", "rig", "act", "attach", "animate", "motion", "follow", "car", "drive", "light", "lighting"],
      description:
        "mesh: your own vertices and faces, the main way to build. outline: draw a flat outline with points and give it thickness, for walls, blades, panels and logos. " +
        "lathe: spin a profile around the up axis, for vases, wheels, barrels and columns. pipe: a round tube along a path of vertices, for cables, limbs, handles and branches. " +
        "add: a plain primitive, only for something that really is one or as a cutter for boolean. text: 3D letters. edit: move, resize or recolor an object. " +
        "faces: change the faces of an object that point one way. modifier: add a non-destructive modifier. " +
        "boolean: cut, join or intersect with another object. duplicate: copy an object. delete: remove an object. " +
        "effect: a particle effect such as fire, smoke or magic, made from a preset, layers or both. Give object to change an existing one. " +
        "sculpt: the mesh engine. Melts and carves shapes into one smooth skin, for creatures, characters, rocks, trees and anything organic. loft: a smooth body through cross sections, for hulls, cars, wings and limbs. " +
        "sweep: draws the outline in points along a path of vertices, for rails, roads, trims, frames and tracks. along: copies of an object evenly along a path, for sleepers, posts, steps and fences. " +
        "scatter: copies of an object all over the surface of on, for grass, trees, rocks and rivets. texture: a painted surface from a preset, your own paint layers or both. " +
        "rig: puts bones into a sculpted body so it bends like a real animal or person. act: makes a rigged or attached body walk, run, breathe, attack or roar with feet that stay on the ground. The reply says when each foot lands. motion: a ready motion on an object. follow: carry an object along a path, nose first. Its front, -Y, points ahead. " +
        "attach: make a part follow another, like a hand on an arm, and set the joint it turns around. animate: give an object keyframes, replacing any it had. " +
        "car: makes a finished vehicle drivable, with a real spring and shock at every wheel. Give the body as object, wheels, and opens for a hood, doors or tailgate. Loose parts join the wheel or body they sit on by themselves. After it the user can press Drive in RuVoai and steer it. " +
        "drive: a test drive of that car as animation, with the wheels, springs, body roll, engine and suspension sound worked out for real. act picks the course. car and drive need RuVoai 1.0.9. " +
        "light: a lamp or spotlight. Give object to change an existing one. lighting: the sun, time of day, shadows and baseplate.",
    },
    object: str("The object to act on, by name. Needed by every op that changes an existing object."),
    name: str("Name for the new object, or a new name when editing."),
    shape: { type: "string", enum: ["Cube", "UvSphere", "IcoSphere", "Cylinder", "Cone", "Torus", "Plane", "Circle", "Grid", "Wedge", "CornerWedge", "Pyramid", "Tube", "Capsule", "Stairs", "Arch", "Gear", "Path"], description: "For add." },
    segments: { type: "integer", description: "Roundness for add, lathe and pipe, or the number of steps, teeth or cells." },
    rings: { type: "integer", description: "For add: second detail setting on spheres, toruses and grids." },
    inner: num("For add: inner radius of a Tube, Torus, Arch or Gear, or top radius of a Cone, from 0 to 0.98."),
    text: str("For text: what it says."),
    vertices: { type: "array", items: { type: "array", items: { type: "number" }, minItems: 3, maxItems: 3 }, description: "For mesh: the points. For pipe, sweep, along and follow: the path, through every point given." },
    points: { type: "array", items: { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 }, description: "For outline: corners [x, y] in order, never crossing itself. It lies flat and gets thicker upward, so use rotation to stand it up. For lathe: [radius, height] pairs from one end to the other. For sweep: the cross section, [right, up] from the path." },
    radius: num("For pipe."),
    faces: { type: "array", items: { type: "array", items: { type: "integer" }, minItems: 3 }, description: "For mesh: vertex numbers from 0, counter-clockwise seen from outside." },
    position: vec("Center of the object [x, y, z]. For duplicate: where the copy goes."),
    rotation: vec("Turn around x, y, z in degrees."),
    size: vec("Full width, depth and height [x, y, z] before rotation."),
    color: str("Hex color such as #C0392B."),
    metallic: num("0 to 1."),
    roughness: num("0 is mirror-smooth, 1 is matte."),
    glow: num("Light given off, 0 and up."),
    opacity: num("0 to 1."),
    smooth: { type: "boolean", description: "Smooth or flat shading." },
    visible: { type: "boolean" },
    side: { type: "string", enum: ["top", "bottom", "left", "right", "front", "back", "all"], description: "For faces: which faces, by the way they point in the object's own space." },
    action: { type: "string", enum: ["extrude", "scale", "inset", "bevel", "subdivide", "delete"], description: "For faces." },
    amount: num("For faces: distance to extrude, how much to scale (0.5 is half), or width of the inset or bevel. For outline: the thickness. For motion: how far in units, or degrees for Swing and Wave."),
    far_only: { type: "boolean", description: "For faces: only the outermost faces on that side, such as the tip you just extruded." },
    modifier: { type: "string", enum: ["Subsurf", "Mirror", "Array", "RadialArray", "Solidify", "Bevel", "Decimate", "Remesh", "Smooth", "SimpleDeform", "Displace", "Cast", "Wireframe", "Skin", "Screw", "Triangulate", "Weld"], description: "For modifier." },
    settings: {
      type: "object",
      description:
        "For car: {speed: top speed in units a second, 45 by default; power: 0.55; springs: bounces a second, 1 soft to 3 racing, 1.5; shocks: 0.32; travel: 0.42 of the wheel radius; steer: 32 degrees; grip: 1.05; drive: all|front|rear}. For modifier; anything left out keeps its default. Subsurf {levels}. Mirror {axis:[bool,bool,bool]}. Array {count, offset:[x,y,z], relative}. RadialArray {count, axis:0|1|2, angle}. " +
        "Solidify {thickness}. Bevel {width, segs, angle}. Decimate {ratio}. Remesh {res}. Smooth {factor, iters}. SimpleDeform {kind:Twist|Bend|Taper|Stretch, axis, amount}. " +
        "Displace {strength, scale, seed}. Cast {factor}. Wireframe {thickness}. Skin {radius, sides, smooth}. Screw {angle, steps, height}. Weld {dist}.",
    },
    preset: { type: "string", enum: [...new Set([...EFFECTS, ...TEXTURES, "None"])], description: `For effect, what to start from: ${EFFECTS.join(", ")}. On an existing effect it replaces its layers. For texture: ${TEXTURES.join(", ")}, or None to take it off.` },
    layers: { type: "array", items: layer, maxItems: 20, description: "For effect: layers to add or change, up to 8 in one effect. They are played together." },
    length: num("For effect: seconds before bursts repeat. For animate: length of the whole animation in seconds, shared by every object, 2 by default."),
    scale: num("For effect: overall scale, 1 by default."),
    keys: {
      type: "array",
      maxItems: 1000,
      description: "For animate: keyframes. Everything in them is measured from where the object normally is, so a key with only a time is its normal pose.",
      items: {
        type: "object",
        required: ["time"],
        additionalProperties: false,
        properties: {
          time: num("Seconds from the start, 0 to 120."),
          move: vec("How far it has moved, along the scene's x, y and z."),
          turn: vec("Degrees turned around the scene's x, y and z axes, about its joint. Less than 180 from one key to the next."),
          scale: vec("Times its normal size, such as [1.2, 1.2, 0.8] for a squash."),
          ease: { type: "string", enum: ["Linear", "Sine", "Quad", "Cubic", "Expo", "Back", "Bounce", "Elastic", "Hold"], description: "How it goes from this key to the next. Sine by default." },
          way: { type: "string", enum: ["In", "Out", "InOut"], description: "In starts slowly, Out ends slowly. InOut by default." },
        },
      },
    },
    looped: { type: "boolean", description: "For animate: whether the whole animation repeats." },
    to: str("For attach: the object to follow, or an empty string to let go."),
    joint: vec("For attach, animate, motion and follow: the point in the scene the part turns around, such as the shoulder for an arm. Measured in the normal pose."),
    bones: { type: "array", maxItems: 80, description: "For rig: the skeleton, each bone from the joint it turns at to its other end. Name them for what they are, such as Thigh back L, Shin back L, Foot back L, Neck, Head, Jaw, Tail 1. Or give to instead, for clothes and armor that move with a body that has bones.", items: { type: "object", required: ["name", "from", "to"], additionalProperties: false, properties: { name: str("Its name."), from: vec("The joint it turns at."), to: vec("Its other end."), parent: str("The bone it hangs from."), thickness: num("How thick the body is around it.") } } },
    act: { type: "string", enum: ["Walk", "Run", "Trot", "Idle", "Jump", "Fly", "Swim", "Attack", "Wave", "Roar", "bumps", "jump", "slalom", "circle", "launch"], description: "For act, the ones with a capital. For drive, the course: bumps, jump, slalom, circle or launch, which is full throttle and then hard braking." }, distance: num("For act: how far it goes, so the feet match the ground."), direction: vec("For act: which way, [0, -1, 0] by default."),
    light: { type: "string", enum: ["Point", "Spot"], description: "For light. Spots shine straight down until rotated." },
    brightness: num("For light: 0 to 100, usually 1 to 5."),
    range: num("For light: how far it reaches."),
    angle: num("For light: width of a spot's cone in degrees."),
    time_of_day: num("For lighting: hour from 0 to 24. 14 is a bright afternoon, 17.6 sunset, 22 night."),
    sun: num("For lighting: sun strength, 1 is normal."),
    shadows: { type: "boolean", description: "For lighting." },
    baseplate: { type: "boolean", description: "For lighting: show the checkered floor at z = 0. It is only a backdrop and isn't exported." },
    shapes: { type: "array", items: lump, maxItems: 200, description: "For sculpt: worked through in order, so cut after adding." },
    blend: num("For sculpt: how far shapes melt together, 0.1 by default. About a third of the thinner part looks natural."),
    detail: whole("For sculpt: cells along its longest side, 80 by default. 40 is chunky, 150 fine."),
    bumps: num("For sculpt: height of natural lumps all over, 0 by default."), bump_size: num("For sculpt: how wide those lumps are."),
    seed: whole("For sculpt and scatter: another number gives another result."),
    fur: num("For sculpt: length of real fur all over, such as 0.08 on a 1.5-unit animal. None by default."), scales: num("For sculpt: size of overlapping reptile scales all over. None by default."), comb: vec("For sculpt: the way the fur lies, backward and down by default."), soft: num("For sculpt: distance over which colors run into each other."),
    sections: { type: "array", items: section, minItems: 2, maxItems: 200, description: "For loft, from one end to the other." },
    closed: yes("For sweep, along, follow and loft: the path runs back into its start, such as a track."),
    curved: yes("For sweep, along, follow and loft: smooth through the points, on by default. Turn it off for straight runs with corners."),
    twist: num("For sweep: degrees it turns along the way."), taper: num("For sweep: size at the end, 1 is unchanged."),
    on: str("For scatter: the object whose surface to cover."), count: whole("For along and scatter: how many copies, up to 5000. They become one object. For sculpt: how many hairs, up to 30000, worked out by default."),
    sizes: pair("For scatter: smallest and biggest, times the original. [0.8, 1.2] by default."), spacing: num("For scatter: closest two may be."),
    upright: yes("For along and scatter: always stand straight up instead of leaning with the path or surface."), steep: num("For scatter: steepest slope covered in degrees, 60 by default. 180 covers undersides too."),
    paint: { type: "array", items: paint, maxItems: 12, description: "For texture: layers painted over the base or preset, in order." }, base: str("For texture: hex color under everything."), repeat: num("For texture: real size of one repeat in units."),
    wheels: { type: "array", items: { type: "string" }, minItems: 3, maxItems: 12, description: "For car: the wheels by name, each one whole wheel or its tire. Rims, discs and nuts inside it follow it." },
    opens: { type: "array", maxItems: 12, items: { type: "object", required: ["object", "turn"], additionalProperties: false, properties: { object: str("The part that swings open. Attach what sits on it to it first."), turn: vec("Degrees around x, y and z when open. A hood hinged at the windshield is about [-54, 0, 0]."), joint: vec("Where its hinge is in the scene.") } }, description: "For car: the parts that open." },
    motion: { type: "string", enum: ["Spin", "Bob", "Sway", "Swing", "Pulse", "Shake", "Bounce", "Wave", "PopIn", "DropIn", "FadeOut"], description: "For motion. All loop cleanly except PopIn, DropIn and FadeOut. Bob, Sway, Bounce and DropIn move along axis; Spin, Swing and Wave turn around it at the joint." },
    axis: vec("For motion: the scene's direction it moves along or turns around, up by default."), times: whole("For motion: how many turns, beats or bounces between start and end."),
    offset: num("For motion: 0 to 1, how far into the cycle it starts. Give neighbours different ones so they don't move in lockstep."),
    start: num("For motion and follow: seconds."), end: num("For motion and follow: seconds. The end of the animation by default."),
    face: yes("For follow: turn with the path, on by default."), coast: yes("For follow: gain speed downhill and lose it uphill, like a roller coaster."),
    with: str("For boolean: the other object. It is used up."),
    how: { type: "string", enum: ["subtract", "union", "intersect"], description: "For boolean." },
  },
};

const soundLayer = {
  type: "object", required: ["name"], additionalProperties: false,
  properties: {
    name: str("Using the name of a layer it already has changes only the settings you give."), remove: yes("Take this layer out."), on: { type: "boolean" },
    recording: str("Title of a real recording from find_sounds."), start: num("Seconds into the recording to begin."), speed: num("How fast it plays. Slower is also deeper and bigger: 0.5 turns a dog into a beast."), muffle: num("0 to 1, as if behind a wall or far away."), reverse: yes("Play it backwards."),
    at: num("Seconds in when it starts."), length: num("Seconds it lasts."), volume: num("0 to 1. Keep footsteps and small things below 0.4."), pan: pair("Left -1 to right 1, at the start and end, for things that pass by."),
    repeat: whole("How many times it happens."), gap: num("Seconds between repeats."), uneven: num("0 to 1. Real things are never perfectly regular, so keep it above 0.1."),
  },
};
const none = { type: "object", properties: {}, additionalProperties: false };
const nameOf = (d: string) => str(d);

export const TOOLS = [
  {
    name: "list_objects",
    title: "Find scene objects",
    description: "Search the live scene by object name, optionally return only selected objects. Returns real object metadata, not guessed names.",
    inputSchema: { type: "object", properties: { query: str("Optional case-insensitive part of the object name."), selected_only: yes("Return only currently selected objects.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "scene_stats", title: "Scene statistics",
    description: "Read exact scene totals: objects, selected and hidden items, mesh vertices/faces/triangles, modifiers, lights, effects, animation and references.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "selected_objects", title: "Read selection",
    description: "Return the full metadata for every object currently selected in the live editor.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "object_bounds", title: "Measure object bounds",
    description: "Return local and world-space minimum, maximum, size and center for one object, accounting for its transform.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Exact object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_materials", title: "Inspect materials",
    description: "Read all material slots and their serialized properties for one object.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Exact object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_modifiers", title: "Inspect modifier stack",
    description: "Read the complete enabled and disabled modifier stack for one object.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Exact object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_animation", title: "Inspect animation",
    description: "Read the animation clip and keyframes. Optionally limit the result to one named object.",
    inputSchema: { type: "object", properties: { name: str("Optional object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_lights", title: "Inspect scene lighting",
    description: "Read every light's type, transform, color, power, range and cone, plus environment settings.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_references", title: "Inspect references",
    description: "Read the reference image and video items stored in the current scene.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_sounds", title: "Inspect scene audio",
    description: "Read the sound objects, layers, timing, looping and playback settings in the current scene.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_scene_health", title: "Audit scene health",
    description: "Run the scene geometry audit and report floating parts, gaps, holes and mesh issues.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "set_transform", title: "Set object transform",
    description: "Set only the supplied position, rotation and/or size values on an existing object. Unspecified values stay unchanged.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Target object."), position: vec("New world position."), rotation: vec("New Euler rotation in degrees."), size: vec("New full dimensions.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_material", title: "Set object material",
    description: "Update the supplied base material properties on an existing object without rebuilding its mesh.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Target object."), color: str("Hex base color."), metallic: num("Metalness from 0 to 1."), roughness: num("Roughness from 0 to 1."), opacity: num("Opacity from 0 to 1."), glow: num("Emission strength.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "duplicate_object", title: "Duplicate object",
    description: "Duplicate one existing object and optionally place the copy at a new position.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Object to duplicate."), position: vec("Optional new world position.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "delete_object", title: "Delete object",
    description: "Delete one named object from the current scene. This is undoable.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Object to delete.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "add_primitive", title: "Add primitive",
    description: "Create one mesh primitive with a real name, transform and optional color and segment settings.",
    inputSchema: { type: "object", required: ["shape"], properties: { shape: { type: "string", enum: ["Cube", "UvSphere", "IcoSphere", "Cylinder", "Cone", "Torus", "Plane", "Circle", "Grid", "Wedge", "CornerWedge", "Pyramid", "Tube", "Capsule", "Stairs", "Arch", "Gear", "Path"] }, name: str("Object name."), position: vec("World position."), size: vec("Full dimensions."), rotation: vec("Euler rotation in degrees."), color: str("Hex base color."), segments: whole("Radial or linear detail."), rings: whole("Secondary detail.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_modifier", title: "Add modifier",
    description: "Add a non-destructive modifier to an existing mesh. Use settings appropriate to the selected modifier.",
    inputSchema: { type: "object", required: ["name", "modifier"], properties: { name: str("Target object."), modifier: { type: "string", enum: ["Subsurf", "Mirror", "Array", "RadialArray", "Solidify", "Bevel", "Decimate", "Remesh", "Smooth", "SimpleDeform", "Displace", "Cast", "Wireframe", "Skin", "Screw", "Triangulate", "Weld"] }, settings: { type: "object", description: "Modifier-specific settings. For example Subsurf {levels:2}, Bevel {width:0.04,segs:3}, Remesh {res:0.08}, Smooth {factor:0.5,iters:3}." } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "sculpt_mesh", title: "Create sculpted mesh",
    description: "Create one continuous blended sculpt surface from ordered additive, subtractive, keep and paint shapes. Use broad forms first, then anatomy and small forms.",
    inputSchema: { type: "object", required: ["name", "shapes"], properties: { name: str("New sculpt name."), position: vec("World position."), color: str("Base color."), detail: whole("Surface resolution, normally 100 to 160."), blend: num("Blend distance between forms."), shapes: { type: "array", items: lump, minItems: 1, maxItems: 200 } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "texture_object", title: "Texture object",
    description: "Apply a procedural material preset and optional layered paint recipe to an existing object.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Target object."), preset: { type: "string", enum: TEXTURES }, base: str("Base tint in hex."), repeat: num("Real-world repeat size."), paint: { type: "array", items: paint, maxItems: 12 } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "boolean_objects", title: "Boolean two objects",
    description: "Subtract, union or intersect two meshes. The second object is consumed by the operation.",
    inputSchema: { type: "object", required: ["object", "with"], properties: { object: str("Main mesh to keep."), with: str("Cutter or second mesh."), how: { type: "string", enum: ["subtract", "union", "intersect"] } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "edit_faces", title: "Edit mesh faces",
    description: "Select faces by their local direction and extrude, inset, bevel, subdivide or delete them.",
    inputSchema: { type: "object", required: ["name", "side", "action"], properties: { name: str("Target mesh."), side: { type: "string", enum: ["top", "bottom", "left", "right", "front", "back", "all"] }, action: { type: "string", enum: ["extrude", "scale", "inset", "bevel", "subdivide", "delete"] }, amount: num("Distance, scale or width."), far_only: yes("Only the outermost faces in that direction.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "add_light", title: "Add light",
    description: "Create a point light or spotlight with position, direction, color, power, range and cone angle.",
    inputSchema: { type: "object", required: ["name", "position", "light"], properties: { name: str("Light name."), position: vec("World position."), rotation: vec("Euler rotation in degrees."), light: { type: "string", enum: ["Point", "Spot"] }, color: str("Hex color."), brightness: num("Power, normally 1 to 5."), range: num("Reach in scene units."), angle: num("Spot cone width in degrees.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "inspect_visibility", title: "Inspect visibility",
    description: "List all scene objects with their visibility and current selection state.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_object_links", title: "Inspect object hierarchy",
    description: "Read an object's parent, children and local attachment joint.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_mesh_components", title: "Inspect mesh components",
    description: "Find disconnected vertex components and report their vertex counts, largest first.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_scene_settings", title: "Inspect scene settings",
    description: "Read environment lighting, animation clip settings and object count.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "rename_object", title: "Rename object",
    description: "Rename one object without changing its geometry or transform.",
    inputSchema: { type: "object", required: ["name", "new_name"], properties: { name: str("Current exact name."), new_name: str("New object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_visibility", title: "Set object visibility",
    description: "Show or hide one object in the scene without deleting it.",
    inputSchema: { type: "object", required: ["name", "visible"], properties: { name: str("Object name."), visible: yes("True to show, false to hide.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_parent", title: "Attach object to parent",
    description: "Attach one object to another so it follows the parent, optionally setting the joint position.",
    inputSchema: { type: "object", required: ["name", "parent"], properties: { name: str("Child object name."), parent: str("Parent object name."), joint: vec("Optional world-space joint position.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_effect", title: "Add particle effect",
    description: "Create a named particle effect using a built-in preset and optional custom particle layers.",
    inputSchema: { type: "object", required: ["name", "preset"], properties: { name: str("Effect name."), preset: { type: "string", enum: EFFECTS }, position: vec("World position."), layers: { type: "array", items: layer, maxItems: 20 }, length: num("Loop duration in seconds."), scale: num("Overall effect scale.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_scene_lighting", title: "Set scene lighting",
    description: "Set time of day, sun strength, shadow state and baseplate visibility.",
    inputSchema: { type: "object", properties: { time_of_day: num("Hour from 0 to 24."), sun: num("Sun strength."), shadows: yes("Enable shadows."), baseplate: yes("Show the baseplate.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_text", title: "Create 3D text",
    description: "Create an editable 3D text object with position, size and color.",
    inputSchema: { type: "object", required: ["text"], properties: { name: str("Object name."), text: str("Text content."), position: vec("World position."), size: vec("Optional full dimensions for the text object."), color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "inspect_active_object", title: "Inspect active object",
    description: "Read the full live metadata for the current active object without needing its name.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_effects", title: "Inspect particle effects",
    description: "Read all particle effects, their transforms, scale and layer settings.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_transforms", title: "Inspect transforms",
    description: "Read position, rotation and dimensions for all objects or one named object.",
    inputSchema: { type: "object", properties: { name: str("Optional exact object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_object_geometry", title: "Inspect object geometry",
    description: "Read vertex, face and triangle counts, local bounds, modifier count and skin state for one mesh.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_mesh_edges", title: "Inspect mesh edge defects",
    description: "Report exact boundary and non-manifold edge counts, plus up to 500 example edge index pairs.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_scene_bounds", title: "Measure scene bounds",
    description: "Return the combined world-space bounds of all visible mesh objects.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_material_summary", title: "Summarize scene materials",
    description: "List material slots for every object, including color, metallic, roughness and texture names.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_animation_summary", title: "Summarize animation",
    description: "Return total animated object count, keyframe count, clip length and looping state.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_selection_bounds", title: "Measure selected objects",
    description: "Return the combined world-space bounds and center of the current visible mesh selection.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_triangle_budget", title: "Inspect triangle budget",
    description: "List base triangle counts and modifier counts per mesh, largest meshes first, plus a scene total.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "move_object", title: "Move object",
    description: "Set an object's world position while leaving its rotation and size unchanged.",
    inputSchema: { type: "object", required: ["name", "position"], properties: { name: str("Object name."), position: vec("New world position.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "rotate_object", title: "Rotate object",
    description: "Set an object's Euler rotation in degrees while leaving its position and size unchanged.",
    inputSchema: { type: "object", required: ["name", "rotation"], properties: { name: str("Object name."), rotation: vec("New Euler rotation in degrees.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "scale_object", title: "Resize object",
    description: "Set an object's full dimensions while leaving its position and rotation unchanged.",
    inputSchema: { type: "object", required: ["name", "size"], properties: { name: str("Object name."), size: vec("New full dimensions.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "hide_object", title: "Hide object",
    description: "Hide one object without deleting it.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "show_object", title: "Show object",
    description: "Make one hidden object visible again.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "apply_bevel", title: "Apply bevel modifier",
    description: "Add a non-destructive bevel modifier with a chosen width and segment count.",
    inputSchema: { type: "object", required: ["name", "width"], properties: { name: str("Mesh object name."), width: num("Bevel width."), segments: whole("Bevel segments, normally 2 to 4.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "apply_subdivision", title: "Apply subdivision modifier",
    description: "Add a non-destructive Catmull-Clark subdivision modifier.",
    inputSchema: { type: "object", required: ["name", "levels"], properties: { name: str("Mesh object name."), levels: whole("Subdivision levels, normally 1 or 2.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "apply_mirror", title: "Apply mirror modifier",
    description: "Add a live mirror modifier on the selected local axes.",
    inputSchema: { type: "object", required: ["name", "axis"], properties: { name: str("Mesh object name."), axis: { type: "array", items: { type: "boolean" }, minItems: 3, maxItems: 3, description: "Mirror X, Y and Z axes." } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "apply_remesh", title: "Apply remesh modifier",
    description: "Add a remesh modifier at the requested voxel resolution.",
    inputSchema: { type: "object", required: ["name", "resolution"], properties: { name: str("Mesh object name."), resolution: num("Voxel resolution; smaller values create more detail.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "apply_smooth", title: "Apply smooth modifier",
    description: "Add a non-destructive mesh smoothing modifier with factor and iteration count.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name."), factor: num("Smoothing factor from 0 to 1."), iterations: whole("Number of smoothing iterations.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "inspect_mesh_uvs", title: "Inspect UV coordinates",
    description: "Audit UV coordinate count, missing corners, non-finite coordinates and coordinates outside the 0 to 1 tile.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_mesh_creases", title: "Inspect edge creases",
    description: "Read crease edge count, average crease weight and maximum crease weight.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_object_metadata", title: "Inspect object metadata",
    description: "Read primitive identity, external mesh asset id, source credit, lock state, visibility and smooth angle.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_surface", title: "Inspect surface shading",
    description: "Read smooth and flat face counts, material slot count and object smooth angle.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_scene_objects_by_type", title: "Count scene object types",
    description: "Count mesh objects, lights, particle effects and bones in the current scene.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_asset_credits", title: "Inspect asset credits",
    description: "List imported assets that carry source credits or external mesh asset identifiers.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_scene_visibility", title: "Inspect scene visibility",
    description: "Read visible, hidden and selected object counts in the current scene.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_scene_materials", title: "Inspect all scene materials",
    description: "Read every material slot in the scene, including names, colors, metalness, roughness, emission and texture.",
    inputSchema: none, annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_object_smoothness", title: "Inspect object smoothness",
    description: "Read smooth and flat polygon counts and the smooth shading angle for one mesh.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_mesh_degeneracy", title: "Inspect degenerate faces",
    description: "Count faces with fewer than three corners or near-zero area.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_mesh_quality", title: "Run mesh quality audit",
    description: "Audit one mesh for invalid vertex positions and face indices, degenerate faces, open boundaries, non-manifold edges, isolated vertices and zero-length edges. Returns a quality_ok flag and exact counts.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_mesh_vertex_density", title: "Inspect vertex density",
    description: "Measure mesh bounds volume and vertex density to help identify over-dense or under-resolved areas.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "inspect_modifier_estimate", title: "Estimate evaluated triangles",
    description: "Estimate evaluated triangle count after the current modifier stack and flag potentially expensive stacks.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Mesh object name.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "set_smooth_shading", title: "Set smooth shading",
    description: "Set the smooth-shading flag on an object without changing its geometry.",
    inputSchema: { type: "object", required: ["name", "smooth"], properties: { name: str("Object name."), smooth: yes("True for smooth shading, false for flat.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_pipe", title: "Create pipe mesh",
    description: "Create a round mesh tube along a 3D path, useful for hoses, rails, cables and pipes.",
    inputSchema: { type: "object", required: ["vertices", "radius"], properties: { name: str("Object name."), vertices: { type: "array", minItems: 2, items: vec("Path point.") }, radius: num("Tube radius."), segments: whole("Radial segments."), color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_loft", title: "Create lofted mesh",
    description: "Create a smooth body through cross sections, ideal for car bodies, hulls, wings and shaped shells.",
    inputSchema: { type: "object", required: ["sections"], properties: { name: str("Object name."), sections: { type: "array", minItems: 2, maxItems: 200, items: section }, curved: yes("Smooth between sections."), color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_sweep", title: "Create swept mesh",
    description: "Sweep a 2D cross-section along a 3D path to create trims, rails, road barriers and shaped tubing.",
    inputSchema: { type: "object", required: ["vertices", "points"], properties: { name: str("Object name."), vertices: { type: "array", minItems: 2, items: vec("Path point.") }, points: { type: "array", minItems: 2, items: pair("Cross-section point [right, up].") }, closed: yes("Close the path."), curved: yes("Smooth the path."), color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_mesh", title: "Create custom mesh",
    description: "Create a mesh from explicit vertices and polygon faces. Face indices start at zero.",
    inputSchema: { type: "object", required: ["vertices", "faces"], properties: { name: str("Object name."), vertices: { type: "array", minItems: 3, items: vec("Vertex position.") }, faces: { type: "array", minItems: 1, items: { type: "array", minItems: 3, items: { type: "integer" } } }, color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_outline", title: "Create extruded outline",
    description: "Create a solid mesh from a flat 2D polygon outline and a thickness value.",
    inputSchema: { type: "object", required: ["points", "thickness"], properties: { name: str("Object name."), points: { type: "array", minItems: 3, items: pair("Outline corner [x, y].") }, thickness: num("Extrusion thickness."), position: vec("World position."), rotation: vec("Euler rotation in degrees."), color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_animation", title: "Animate object",
    description: "Set an object's keyframes and clip length, optionally looping the resulting animation.",
    inputSchema: { type: "object", required: ["name", "keys"], properties: { name: str("Object name."), keys: { type: "array", minItems: 1, maxItems: 1000, items: { type: "object", required: ["time"], properties: { time: num("Seconds from clip start."), move: vec("Position offset."), turn: vec("Rotation in degrees."), scale: vec("Scale multiplier."), ease: { type: "string", enum: ["Linear", "Sine", "Quad", "Cubic", "Expo", "Back", "Bounce", "Elastic", "Hold"] }, way: { type: "string", enum: ["In", "Out", "InOut"] } }, additionalProperties: false } }, length: num("Clip duration in seconds."), looped: yes("Loop the clip.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_texture_layer", title: "Add procedural texture layers",
    description: "Apply a base tint and multiple procedural texture layers to an existing object's material.",
    inputSchema: { type: "object", required: ["name", "paint"], properties: { name: str("Target object."), base: str("Base tint in hex."), repeat: num("World-space repeat size."), paint: { type: "array", minItems: 1, maxItems: 12, items: paint } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_object_color", title: "Set object color",
    description: "Change only the base color of one object.",
    inputSchema: { type: "object", required: ["name", "color"], properties: { name: str("Object name."), color: str("Hex color.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_object_roughness", title: "Set object roughness",
    description: "Change only the roughness of one object's material.",
    inputSchema: { type: "object", required: ["name", "roughness"], properties: { name: str("Object name."), roughness: num("Roughness from 0 to 1.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_object_metallic", title: "Set object metalness",
    description: "Change only the metallic value of one object's material.",
    inputSchema: { type: "object", required: ["name", "metallic"], properties: { name: str("Object name."), metallic: num("Metalness from 0 to 1.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_object_glow", title: "Set object emission",
    description: "Change only the emission strength of one object's material.",
    inputSchema: { type: "object", required: ["name", "glow"], properties: { name: str("Object name."), glow: num("Emission strength.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "set_object_opacity", title: "Set object opacity",
    description: "Change only the opacity of one object's material.",
    inputSchema: { type: "object", required: ["name", "opacity"], properties: { name: str("Object name."), opacity: num("Opacity from 0 to 1.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_array_modifier", title: "Add array modifier",
    description: "Add a non-destructive repeated-copy modifier with count, offset and relative positioning.",
    inputSchema: { type: "object", required: ["name", "count"], properties: { name: str("Mesh object name."), count: whole("Number of copies."), offset: vec("Relative or absolute XYZ offset."), relative: yes("Interpret offset relative to object dimensions.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "inspect_object",
    title: "Inspect one object",
    description: "Read the exact live properties of one named object: transform, dimensions, material color, modifiers, face count, visibility and attachment data.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Exact object name, case-insensitive.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "mesh_topology",
    title: "Inspect mesh topology",
    description: "Measure the actual mesh of a named object: vertices, faces, edges, open boundary edges, non-manifold edges and isolated vertices. Use before and after sculpting to catch topology problems.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("Name of a mesh object.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "get_scene",
    title: "Read the scene",
    description: "List every object in the open RuVoai project with its name, position, rotation, size, color, modifiers and face count.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "python",
    title: "Model with Python",
    description:
      "The best way to build anything detailed: Blender's Python, run inside RuVoai. bpy, bmesh, mathutils and math work as in Blender: meshes, curves, text, materials with Principled BSDF, all usual modifiers and operators, booleans, keyframes. A whole car, house or machine of hundreds of parts fits in one script, and the user watches it grow part by part.\n" +
      "import real adds shaping tools that save most of the typing. They return ordinary Blender objects:\n" +
      "real.mat('#7a1020', metallic, roughness, glow, alpha). Give it, or a hex color, as material below.\n" +
      "real.loft(name, sections, material, mirror=True): a skin over cross sections, each a list of [x, y, z]. With mirror they are only the +X half from bottom middle to top middle. For bodies, hulls, wings, bottles, limbs.\n" +
      "real.body(name, lines, material, along, across, creases, shape): the best start for a car, boat or helmet. One seamless smooth skin drawn with 6 to 9 guide lines, from the sill up to the roof. Each line runs from the middle of the front (x = 0) around the +X side to the middle of the back, all with the same number of points. creases are the numbers of lines that stay sharp, shape(p) can bulge it for fenders.\n" +
      "s = real.on(body), then s.split(body, outline, side, name, gap, depth, material, sink): cuts a door, hood, tailgate or window out of the skin and gives it back as its own part that follows the same curve, with a real gap. Needs RuVoai 1.0.9, like real.body.\n" +
      "real.sheet(name, f, across, along, thickness, material): f(u, v) gives [x, y, z] for 0 to 1. For bent sheet metal, hoods, cloth, terrain. real.rib(t, start, end) is a soft step to press ribs and domes into it.\n" +
      "real.sweep(name, path, profile, material, closed): profile is a radius, a function of 0 to 1 for tapering, or [right, up] points. For pipes, hoses, horns, rails, trims, gutters.\n" +
      "real.lathe(name, [[radius, height], ...], material, at, axis): rims, tires, lamps, columns, knobs.\n" +
      "real.plate(name, outline, thickness, axis, at, material, bevel, holes). Outlines are [x, y] for Z, [x, z] for Y, [y, z] for X. real.rect(w, h, radius, at), real.circle(r, at) and real.curve(points, steps, closed) draw them.\n" +
      "real.cut(object, outline or object, axis, (from, to), at, material): a clean hole.\n" +
      "s = real.on(body, ...) lays details onto a finished, curved surface: s.panel(outline, side, lift, sink, material, name) for lamps, windows, badges and hatches, s.seam(points, side, width, material) for door gaps, s.trim(points, side, radius, material) for raised strips, s.bolts(points, side, size, material), s.letters(text, at, side, size, material), s.at(u, v, side). side is '-Y' for the front with [x, z] points, '+X' or '-X' with [y, z], '+Z' with [x, y].\n" +
      "real.box(name, size, at, material, bevel, turn), real.blob(name, size, at, material, power) for cushions, real.mirror(objects) for the other side, real.around(object, count, center, axis), real.join(name, objects), real.follow([(y, width), ...], y) for smooth widths and heights along a body, real.proportions('pickup')['size'] for real measurements.\n" +
      "The reply has a picture, sizes, mistakes, what print wrote, and, once real.proportions was used, what differs from the real thing. To fix or add something, don't send the script again: give edit with the bits to replace in the last one, and it runs again in place of what it made. It has no files, network or packages, and stops after a minute.",
    inputSchema: { type: "object", properties: { code: str("The whole script."), edit: { type: "array", minItems: 1, maxItems: 60, items: { type: "object", required: ["find", "replace"], additionalProperties: false, properties: { find: str("Text that is in the last script exactly once."), replace: str("What takes its place. To add parts, find a line and give it back with new lines after it.") } }, description: "Instead of code: changes to the last script." }, look: yes("Set false to skip the picture and check.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "how_to",
    title: "Learn how to model it",
    description: "How a skilled modeler builds this kind of thing: the order of work, what parts the real one has, tricks and code patterns. Read the one that fits before building. It holds no ready-made models.",
    inputSchema: { type: "object", required: ["topic"], properties: { topic: { type: "string", enum: Object.keys(GUIDES) } }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "proportions",
    title: "Real measurements",
    description: "Real measurements of cars, pickups, people, animals, furniture and buildings. With compare it measures what you built and says in plain words what is too long, too high or in the wrong place, such as a hood that is too long. Fix those first, since wrong proportions spoil everything on top.",
    inputSchema: { type: "object", required: ["thing"], properties: { thing: str("Such as pickup, sedan, sports car, suv, person, horse, chair or house."), compare: yes("Measure the scene against it.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "blueprint",
    title: "See a blueprint",
    description: "Side, front, back side and top drawings to scale on a grid, without perspective, and the size and middle of every part. Shows what is off that a normal picture hides.",
    inputSchema: { type: "object", properties: { object: nameOf("Only this object.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "build",
    title: "Build",
    description:
      "Add and change objects in RuVoai. Give all the steps for one idea together: they run in order and undo as one. If a step fails, nothing is changed and the reply names the step. " +
      "Model real meshes: one object can be extruded, scaled, inset, beveled and cut many times. The reply already holds a picture from two sides and lists floating parts and holes, so there is no need to ask for them. Send big batches: one detailed build is much faster than many small ones.",
    inputSchema: { type: "object", required: ["steps"], properties: { steps: { type: "array", minItems: 1, maxItems: 200, items: step }, look: yes("Set false to skip the picture and check, when more builds follow at once.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "screenshot",
    title: "See the 3D view",
    description: "Take a picture of the 3D view. Choosing a view other than current moves the user's camera and frames the whole scene. Give time to freeze animations and particle effects at that moment.",
    inputSchema: { type: "object", properties: { view: { type: "string", enum: ["current", "corner", "front", "back", "left", "right", "top"], default: "current" }, time: num("Seconds into the animation or effects, such as 0.3 for the peak of an explosion. Pauses them there.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "capture_turntable",
    title: "Capture every angle",
    description: "Capture a sixteen-view inspection sheet around the selected model: eight horizontal directions, elevated views, top and low views. The user's camera stays where it is. Use this before refining a vehicle or detailed asset so the AI can inspect the silhouette, panels, roof, underside and hidden sides.",
    inputSchema: { type: "object", properties: { object: nameOf("The object to center and inspect. Omit for the whole scene.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "look_around",
    title: "Look from all sides",
    description: "See the model from several sides in one picture, or from exactly where you like with from and at. The user's own view doesn't move. The best way to check your work.",
    inputSchema: { type: "object", properties: { views: { type: "array", items: { type: "string", enum: VIEWS }, maxItems: 16, description: "Six useful sides by default. Give one for a bigger picture." }, object: nameOf("Fill the picture with this object."), from: vec("Where the camera stands. Give at too."), at: vec("What it looks at."), time: num("Seconds into the animation and effects.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "script",
    title: "Build with a script",
    description:
      "Run a short program that makes building steps, for anything with maths, repetition or thousands of parts: spiral stairs, coaster tracks, cities, gears, forests, choreography. The language is Rhai, close to JavaScript. " +
      "Call step(#{ op: \"add\", shape: \"Cube\", position: [x, y, z] }) with exactly the fields a build step takes, up to 5000 times. Maps start with #{ and text can hold values as `Post ${i}`. " +
      "There is let, if, while, loop, for i in 0..10, fn, arrays with push and len, and sin, cos, tan, sqrt, abs, floor, PI(), rad(degrees), deg(radians), lerp(a, b, t), rand(), rand(a, b), seed(n) and print. Angles for sin and cos are in radians. scene holds what get_scene gives. Functions can't see variables outside them and get copies of what they are given, so have them return what they make: parts += leg(0.2). " +
      "Whole-number division drops the rest, so write 1.0 / 3. All steps run at the end, in order, and undo as one; if anything fails nothing changes. Put many repeated parts into one mesh, or use along and scatter, instead of thousands of objects.",
    inputSchema: { type: "object", required: ["code"], properties: { code: str("The program."), look: yes("Set false to skip the picture and check in the reply.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "check_model",
    title: "Check for mistakes",
    description: "Measures the model and lists parts that float without touching anything, with the gap and the nearest part, and meshes with holes or turned inside out. Run it after building and fix what it finds, since small gaps are hard to see in pictures.",
    inputSchema: none,
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "roblox_car",
    title: "Get the car's Roblox code",
    description: "The Luau script that makes the car in the scene drive in Roblox: springs at every wheel, steering, a driver's seat, hood and doors that open, and a bumpy test track. Use the car op first. Give the user the whole script with these steps: export the car as GLB in RuVoai, import it in Studio with Import 3D, put the script in a Script inside the model, press Play. The user can also save it themselves in RuVoai under Export, LUAU. Needs RuVoai 1.0.9.",
    inputSchema: none,
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "find_sounds",
    title: "Find real sounds",
    description: "Searches real recordings by what they are, such as boots on gravel, metal gate or lion. Some are built in, many more come from free sound libraries. Use the titles in the sound tool.",
    inputSchema: { type: "object", required: ["words"], properties: { words: str("One to three plain words.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: true },
  },
  {
    name: "sound",
    title: "Make a sound effect",
    description:
      "Make or change a sound effect from real recordings, one or several layered. Call find_sounds first. The user hears it, and the reply measures its loudness and tone over time so you can judge it. " +
      "Give plays to put it into the animation, on the very moments the picture needs, such as each footfall that act reported. It is also heard in recorded videos.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("The sound's name. An existing name changes that sound."), recording: str("The main recording, by title or by a few words for it."), layers: { type: "array", items: soundLayer, maxItems: 16 }, start: num("Seconds into the recording to begin."), speed: num("How fast the recording plays. Slower is deeper."), length: num("Seconds, up to 30."), volume: num("0 to 1."), room: num("0 to 1, how much echo is heard."), space: num("0 is a small room, 1 a huge hall or valley."), looped: yes("Runs on without a seam, for engines, rain and wind."), plays: { type: "array", items: { type: "number" }, maxItems: 200, description: "Seconds in the animation when it plays. An empty list takes it out." }, remove: yes("Delete the sound.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "record_video",
    title: "Record a video",
    description:
      "Film the scene with its animation, effects and sounds as an MP4 for the user, and see moments from it yourself. It films from the user's view, a named view, or a camera of your own that can move from from/at to to_from/to_at or circle with orbit. Filming takes a while: if the reply says it is still going, call again with check.",
    inputSchema: { type: "object", properties: { length: num("Seconds, 0.3 to 30. The whole animation by default."), start: num("Seconds into the animation to begin."), view: { type: "string", enum: ["current", ...VIEWS] }, object: nameOf("Fill the frame with this object."), from: vec("Where the camera stands."), at: vec("What it looks at."), to_from: vec("Where the camera ends up."), to_at: vec("What it looks at in the end."), orbit: num("Degrees the camera circles, 360 for once around. 0 stays still."), shape: { type: "string", enum: ["wide", "tall", "square"] }, sound: { type: "boolean", default: true }, chase: nameOf("The camera travels along with this object, such as a car's body."), check: yes("Get the video you started earlier.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_reference",
    title: "Add a reference",
    description: "Pin a picture, GIF or MP4/MOV video in the studio to work from, and see it. Give url, which must lead straight to the file and not to a page about it, or data for a small picture you have. Videos on sites like YouTube can't be opened.",
    inputSchema: { type: "object", properties: { url: str("https address of the file, up to 25 MB."), data: str("The picture itself in base64."), name: str("What to call it.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: true },
  },
  {
    name: "see_reference",
    title: "See a reference",
    description: "Look at a picture or video pinned in the studio, by you or by the user. A video comes as a sheet of moments; give start and end to look closely at one movement.",
    inputSchema: { type: "object", properties: { name: str("The newest one by default."), start: num("Seconds."), end: num("Seconds."), remove: yes("Unpin it.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "library",
    title: "Browse what is ready-made",
    description: "Lists every texture, sound, effect and motion preset. Give kind and name to see all layers of one, a good start for making your own.",
    inputSchema: { type: "object", properties: { kind: { type: "string", enum: ["all", "textures", "sounds", "effects"] }, name: str("One preset.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  { name: "face_inset", title: "Inset a face region", description: "Create a real inset border on the selected directional face region, optionally pushing it inward to form a recessed panel or pocket.", inputSchema: { type: "object", required: ["name","side","width"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, width: num("Inset border width in object units."), depth: num("Optional inward depth; use a negative value for a raised panel."), far_only: yes("Only use the outermost faces in that direction.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "face_extrude", title: "Extrude face region", description: "Extrude a real face region and create connecting side walls. Supports directional and outermost-face selection for stepped hard-surface forms.", inputSchema: { type: "object", required: ["name","side","distance"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, distance: num("Extrusion distance; negative values move inward."), far_only: yes("Only the outermost faces in that direction.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "face_bevel", title: "Bevel face region", description: "Round the boundary edges of a directional face region using a multi-segment bevel.", inputSchema: { type: "object", required: ["name","side","width"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, width: num("Bevel width in object units."), far_only: yes("Only use the outermost faces in that direction.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "face_subdivide", title: "Subdivide face region", description: "Add actual mesh topology to a directional face region for later shaping and sculpt preparation.", inputSchema: { type: "object", required: ["name","side"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, far_only: yes("Only use the outermost faces in that direction.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "boolean_cut", title: "Cut a true cavity", description: "Subtract the cutter mesh from the target mesh to create an actual opening, slot, channel or recessed cavity. Cutter remains available for inspection.", inputSchema: { type: "object", required: ["object","cutter"], properties: { object: nameOf("Mesh to cut."), cutter: nameOf("Separate cutter mesh.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "boolean_union", title: "Join intersecting volumes", description: "Union two mesh volumes into one continuous boolean result, removing their internal intersection surfaces.", inputSchema: { type: "object", required: ["object","with"], properties: { object: nameOf("First mesh."), with: nameOf("Second mesh.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "boolean_intersect", title: "Keep boolean intersection", description: "Keep only the overlapping volume shared by two mesh objects.", inputSchema: { type: "object", required: ["object","with"], properties: { object: nameOf("First mesh."), with: nameOf("Second mesh.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "add_solidify", title: "Give a surface wall thickness", description: "Add a non-destructive Solidify modifier to turn an open surface into a shell with controllable wall thickness.", inputSchema: { type: "object", required: ["name","thickness"], properties: { name: nameOf("Target surface."), thickness: num("Wall thickness in object units.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "add_wireframe", title: "Convert surfaces to wireframe", description: "Add a non-destructive Wireframe modifier that creates real struts along mesh edges.", inputSchema: { type: "object", required: ["name","thickness"], properties: { name: nameOf("Target mesh."), thickness: num("Strut thickness.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "add_decimate", title: "Reduce mesh complexity", description: "Add a non-destructive Decimate modifier to reduce polygon count while preserving the overall silhouette as much as possible.", inputSchema: { type: "object", required: ["name","ratio"], properties: { name: nameOf("Target mesh."), ratio: num("Keep ratio from 0.01 to 1.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "add_displace", title: "Displace mesh surface", description: "Add a procedural Displace modifier for controlled surface relief, tread, grain and broad shape variation.", inputSchema: { type: "object", required: ["name","strength","scale"], properties: { name: nameOf("Target mesh."), strength: num("Displacement strength."), scale: num("Pattern scale.") , seed: whole("Deterministic pattern seed.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "add_screw", title: "Revolve profile into geometry", description: "Add a Screw modifier to revolve an open profile around an axis, producing lathed parts, threaded forms and rotational surfaces.", inputSchema: { type: "object", required: ["name","steps"], properties: { name: nameOf("Target profile mesh."), steps: whole("Revolution resolution."), angle: num("Revolution angle in degrees."), height: num("Axial travel during revolution.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "add_radial_array", title: "Repeat around an axis", description: "Add a radial array modifier for evenly spaced repeated geometry around X, Y or Z.", inputSchema: { type: "object", required: ["name","count","axis"], properties: { name: nameOf("Target mesh."), count: whole("Number of copies."), axis: { type: "integer", enum: [0,1,2] }, angle: num("Total rotation angle in degrees.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "add_lathe", title: "Create rotational solid", description: "Create a watertight rotational mesh from a radius-height profile. Useful for tires, rollers, knobs, pipes, vessels and machined forms.", inputSchema: { type: "object", required: ["name","profile"], properties: { name: nameOf("New mesh name."), profile: { type: "array", minItems: 2, maxItems: 256, items: pair("Radius and height.") }, segments: whole("Radial resolution, 3 to 128."), color: str("Optional hex color.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "face_extrude_individual", title: "Extrude faces separately", description: "Extrude each selected directional face independently, keeping separate side walls for repeated panel and tread-like geometry.", inputSchema: { type: "object", required: ["name","side","distance"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, distance: num("Extrusion distance."), far_only: yes("Only outermost faces.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "face_poke", title: "Poke selected faces", description: "Add a center vertex to each selected face and connect it to the face boundary, creating real radial topology for shaping.", inputSchema: { type: "object", required: ["name","side"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, offset: num("Move the new center along the face normal.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "face_fatten", title: "Shrink or fatten face region", description: "Move selected face-region vertices along their normals to create controlled raised or recessed surface forms.", inputSchema: { type: "object", required: ["name","side","distance"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, distance: num("Positive pushes outward; negative pulls inward."), far_only: yes("Only outermost faces.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "face_smooth", title: "Smooth face-region vertices", description: "Relax selected face-region vertices over multiple iterations to remove uneven surface transitions while retaining the overall form.", inputSchema: { type: "object", required: ["name","side"], properties: { name: nameOf("Target mesh."), side: { type: "string", enum: ["top","bottom","left","right","front","back","all"] }, factor: num("Smoothing strength from 0 to 1."), iterations: whole("Number of smoothing passes.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false } },
  { name: "apply_cast", title: "Cast mesh toward a sphere", description: "Add a non-destructive Cast modifier that blends the mesh toward a spherical form.", inputSchema: { type: "object", required: ["name","factor"], properties: { name: nameOf("Target mesh."), factor: num("Blend factor from 0 to 1.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "apply_skin", title: "Generate skin around edges", description: "Add a Skin modifier that turns an edge skeleton into a volumetric mesh with adjustable radius and smoothness.", inputSchema: { type: "object", required: ["name","radius"], properties: { name: nameOf("Edge-based mesh."), radius: num("Base radius."), sides: whole("Radial sides, 3 to 32."), smooth: whole("Smoothing levels.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "apply_simple_deform", title: "Bend or twist mesh", description: "Add a non-destructive deformation modifier for controlled twist, bend, taper or stretch along an axis.", inputSchema: { type: "object", required: ["name","kind","axis","amount"], properties: { name: nameOf("Target mesh."), kind: { type: "string", enum: ["Twist","Bend","Taper","Stretch"] }, axis: { type: "integer", enum: [0,1,2] }, amount: num("Deformation amount; degrees for twist and bend.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "apply_triangulate", title: "Triangulate mesh", description: "Add a Triangulate modifier to convert polygon faces into triangles for export and downstream mesh workflows.", inputSchema: { type: "object", required: ["name"], properties: { name: nameOf("Target mesh.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  { name: "apply_weld", title: "Weld nearby vertices", description: "Add a Weld modifier that merges vertices within a configurable distance to clean coincident geometry.", inputSchema: { type: "object", required: ["name","distance"], properties: { name: nameOf("Target mesh."), distance: num("Merge threshold in object units.") }, additionalProperties: false }, annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false } },
  {
    name: "undo",
    title: "Undo",
    description: "Undo the last change in RuVoai. It may be one the user made, so only use it right after your own build.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "redo",
    title: "Redo",
    description: "Bring back what was just undone.",
    inputSchema: none,
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
];

export const INSTRUCTIONS =
  "RuVoai is a 3D modeling app running on the user's computer. Its MCP server exposes 123 dedicated tools: 50 read-only inspection tools and 73 scene-writing tools. Z is up, the front faces -Y, and right is +X. The floor is at z = 0, and positions are object centers, so a 2-unit cube resting on the floor sits at z = 1. " +
  "Call get_scene before changing an existing scene. Use scene_stats for a compact inventory, selected_objects for the active selection, object_bounds for world-space measurements, inspect_materials and inspect_modifiers before changing surface or geometry stacks, inspect_mesh_components and mesh_topology before repairing meshes, and inspect_scene_health after a major build. Use the focused write tools for small precise edits: face_inset, face_extrude, face_extrude_individual, face_bevel, face_poke, face_fatten, face_smooth, boolean_cut, boolean_union, boolean_intersect, add_solidify, add_wireframe, add_decimate, add_displace, add_screw, add_radial_array, add_lathe, apply_cast, apply_skin, apply_simple_deform, apply_triangulate and apply_weld. Use build or script for complex assets and batches. For AI visual review, capture_turntable takes sixteen views without moving the user's camera; compare it with proportions and blueprint, then repair the actual mesh rather than adding decorative parts to hide mistakes.\n\n" +
  "Build like a skilled 3D modeler. Do not assemble things out of stacked primitives such as cubes, spheres and cylinders. That looks crude, and users have asked for real modeling. Instead:\n" +
  "0. For anything detailed, read how_to for it, get its proportions, and write it in python in one or two long scripts. Build it the way the real one is built, from the inside out: what carries it, what moves it, what people sit on or use, then the skin, then everything fixed to the skin. Aim for 150 to 400 parts on a vehicle or machine: panels with gaps, stepped frames, lamps with lenses inside, vents with blades, bolts, handles, hoses, labels. Never stop at the outer shape.\n" +
  "1. Plan the silhouette, real proportions and separate parts first. Compare with proportions as soon as the body stands and fix that before adding detail.\n" +
  "2. With build steps, make each part a real mesh: sculpt for anything alive or natural, loft for bodies that change shape along their length, outline for anything with a drawn shape, lathe for anything round, sweep and pipe for what follows a path, and mesh for custom forms. \n" +
  "3. Shape it with faces: extrude, then scale the new end (far_only) to taper, and repeat to grow necks, legs, roofs and blades. Inset then extrude inward for windows, panels and sockets.\n" +
  "4. Cut openings with boolean, and round hard edges with a small Bevel modifier. Use Subsurf for organic forms, Mirror for symmetry, Array for repeats and Solidify for thin shells.\n" +
  "5. Add the small details that sell it: trims, seams, frames, bolts and thickness on edges, and use texture for brick, wood, stone, metal, fabric and ground instead of flat color.\n" +
  "6. Every python, build and script answers with a picture and a list of mistakes. Fix what looks wrong: gaps, wrong scale, flat or blocky areas, missing detail. Do at least two rounds.\n" +
  "Work fast by planning first and then sending a lot at once: the whole model in one large script, then one or two large rounds of detail sent as edits to it. Don't build part by part with a look after each. Fewer calls, more in each, and never less detail.\n" +
  "For animals, people and creatures, make the whole body as one sculpt of 25 to 80 shapes: ribcage, belly, hips, neck, skull, muzzle, jaw, cheeks, brow, ears with a Cut inside, and for each leg the thigh or shoulder, lower leg, foot and toes, bent where the real animal bends. Study real anatomy and proportions, turn the head and stagger the legs so it isn't stiff, color it with shape colors and Paint, and give it fur if it has any. Make eyes as separate glossy balls set into sockets with a pupil and a small highlight, and add claws, nose, whiskers and teeth. Then rig it and use act, so it walks on real legs.\n" +
  "If the user or the scene has a reference, call see_reference first and compare your pictures with it.\n" +
  "Use add only for something that really is a plain primitive, or as a cutter for boolean.\n\n" +
  "For fire, smoke, magic, weather, explosions and other VFX, use the effect op. Never model them out of meshes. Work like a VFX artist:\n" +
  "1. Start from the closest preset, then change its layers by name to fit the idea. Presets are about 1 to 3 units across, so set scale to match the scene.\n" +
  "2. Stack layers with different jobs: a bright glowing core, a softer body, fast stretched sparks and slow smoke without glow.\n" +
  "3. Change size, color and opacity over life. Hot things go from pale to saturated to dark, and everything should fade out.\n" +
  "4. Effects point up. Use rotation to aim them, and position to put them at the source, such as the tip of a torch.\n" +
  "5. Take screenshots at several times, such as 0.1, 0.4 and 1, because one moment says little about an effect. After the last picture, run any build step or tell the user to press play.\n" +
  "get_scene lists every effect with all its layers and settings.\n\n" +
  "To animate, work like a character animator:\n" +
  "1. Build moving parts as separate objects. Attach each to the part it hangs from, hand to forearm to upper arm to torso, and give it a joint where it really bends. Moving a part carries everything attached to it.\n" +
  "2. Send all the parts' keys in one build. Start loops and end them on the same pose, so they repeat without a jump.\n" +
  "3. Block the main poses first, then add anticipation before big moves, overshoot after them, and offset the timing of arms, head and tail by a few hundredths of a second so nothing moves in lockstep.\n" +
  "4. Pick easing on purpose: Sine for living things, Quad In for falling, Back or Elastic Out for snappy arrivals, Bounce Out for landing, Linear for wheels and machines.\n" +
  "5. Keep feet on the floor and weight believable. Take screenshots at several times from the side and front, then fix the poses.\n" +
  "6. Use motion for simple loops and arrivals, and follow for anything that travels: trains, cars, birds, cameras' subjects. Then record_video and watch it, since stills hide bad timing.\n" +
  "7. A vehicle with wheels gets the car op once it is built, then drive for a test. Never animate its wheels or bounce by hand. Film it with chase set to its body, once from the front corner and once low and close to a front wheel to see the springs work. Offer the user its Roblox code.\n\n" +
  "For sound, call find_sounds for real recordings and layer what really makes the noise: a hit is the strike, the body ringing and bits falling; a car is the engine, the tyres and the wind. Keep some unevenness, a little room, and small things quiet. Never make beeps or 8-bit tones. Play sounds on the very moment something lands; act tells you when feet do.\n\n" +
  "For mood, use lighting for the time of day and light for lamps, torches, screens and spotlights. Up to 8 lights are drawn at once.";
