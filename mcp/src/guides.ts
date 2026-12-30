// How to build kinds of things well. Techniques only: the AI models everything itself.
const skin = `Working pattern in python:
import real
P = real.proportions('...')['size']                       # real numbers first
paint = real.mat('#20384f', .4, .2); dark = real.mat('#0a0a0b', 0, .7)
W = [(y, half width), ...]; H = [(y, height), ...]         # the outline from above and from the side
rows = []
for y in ys: w, h = real.follow(W, y), real.follow(H, y); rows.append([(0, y, low), (w * .9, y, low), (w, y, ...), ..., (0, y, h)])
body = real.loft('Body', rows, paint, mirror=True)
real.cut(body, outline, 'X', material=dark)                 # openings
s = real.on(body)                                           # make it after the cuts, once
s.seam(...); s.panel(...); s.trim(...); s.bolts(...)
Give every section the same number of points, and use 60 to 140 sections, closer together where the shape bends. Put two rows close together to make a crisp crease.`;

export const GUIDES: Record<string, string> = {
  vehicle: `Vehicles
1. Proportions decide everything. Take length, width, height, wheelbase, track, tire size, overhangs, hood height, beltline and where the windshield starts from proportions, and write them as constants at the top. Place the wheels first and hang the body on them. The usual mistakes: hood too long, cabin too far back, wheels too small, body too high off the ground, windows too tall. Compare before detailing.
2. Inside out. Ladder frame or floor pan with pressed ribs, axles or control arms, springs and dampers, drive shaft, exhaust with muffler. Engine: block, heads, covers, intake runners, headers, pulleys with a belt, hoses, radiator, fan, battery, tanks, washer bottle, cables. Cabin: floor, seats with separate bolsters and headrests, dash, vents, screen, wheel with spokes, console, belts, mirror.
3. Skin. One seamless real.body for the whole car, roof included, from 7 to 9 guide lines: sill, lower door, middle, shoulder crease, beltline, roof edge, roof middle. Then take the doors, hood, tailgate and glass out of it with split, so every gap is real and every panel follows the same curve. Never set a cabin box on top of a body box. The side is never flat: rocker, a hollow above it, a shoulder crease, then it turns in. Seen from above the nose and tail are round: push the corners back by about 0.15 to 0.3. Cut wheel arches a little larger than the tire, the engine bay, the cabin and the lamp and grille openings, so there is real depth behind them.
4. Glass and roof. The windshield starts close to the hood's back edge, leans 28 to 32 degrees from flat on a car and a little steeper on an SUV, and reaches almost to the roof: more than 6 cm of paint above it looks like a forehead. Split the glass with a sink of 5 to 7 mm, put black trim around it, keep pillars thin. A black roof, roof rails and a small spoiler make it modern.
5. Hood, doors and trunk: the hood is its own sheet lying in a shallow step, with a braced inner sheet, so it can open. Doors are seams 5 to 6 mm wide that follow the surface, with handles, hinges, lock, mirror on an arm, window strip.
6. Face and tail. A flat front is the most common mistake. Build it in layers with 3 to 12 cm between them: the grille stands proud, lamps sit back in dark pockets that wrap around the corner, the bumper has deep side intakes and a lower mouth, a lip sticks out below. Grille with a frame, a dark back 10 cm behind it and separate bars or mesh; lamps as a dark housing, chrome rings, lens parts and a clear cover; bumper as a sweep that follows the nose; intakes, plate, badges, tow hooks, sensors. Give it a brand and face of your own.
7. Wheels: tire by lathe with a bulging wall and grooves, tread blocks set around it, rim as a deep barrel with a lip, spokes with real depth, nuts, drilled disc and caliper behind them.
8. Test it. Use the car op with the body, four wheels, and the hood and doors as opens, then drive over bumps and look: tires must not cut the arches at full travel, so leave 6 to 9 cm above them.
9. Paint about 0.4 metallic and 0.15 rough, glass nearly black and 0.03 rough, tires 0.9 rough. Too much chrome looks like a toy.
${skin}`,
  aircraft: `Aircraft and ships
Take span, length and height first. The fuselage or hull is one loft of 40 to 100 sections. Wings are lofts too: an airfoil outline of 16 to 24 points at root and tip, thinner, swept and twisted toward the tip, with a rounded cap. Cut out control surfaces with seams of 1 cm, add hinges and flap tracks. Engines: a lathe for the cowling with a real lip and depth, a spinner, 20 to 40 twisted blades by real.around, exhaust cone. Landing gear: strut, scissor links, brake hoses, doors, small fat tires. Skin panels are seams and rows of rivets along the frames. Windows are small: panels with a rounded outline and a frame. Add antennas, probes, lights, labels, fuel caps. For ships add deck planking, rails with posts, bollards, hatches, rigging, anchor, and a boot stripe at the waterline.
${skin}`,
  building: `Buildings
Real sizes: a storey is 2.8 to 3.2 m, a door 2.05 by 0.9, a sill at 0.9, a stair step 0.17 high and 0.28 deep, a wall 0.25 to 0.4 thick, a railing 1.0.
1. Walls are plates with thickness and holes for every opening, so windows sit back 10 to 15 cm. Never paint windows onto a wall.
2. A window is an outer frame, sash, glazing bars, glass, sill with a drip edge and a lintel. Write one function and call it for each. Doors have a frame, panels pressed in, hinges, handle, threshold, step.
3. Roof: rafters that show under the eaves, 40 to 60 cm of overhang, ridge, tiles or shingles in rows with small random turns, gutter as a sweep of a half round with brackets, downpipes, chimney with a cap and flashing.
4. What makes it real: plinth, corner stones, cornice as a sweep, balcony with a railing, lamps, vents, cables, house number, mailbox, steps, paving, planting against the wall.
5. Use the texture op for brick, plaster, wood and tiles, with repeat set to the real size.
6. Inside, if it can be seen: floors, skirting, stairs, furniture, a lamp that glows.
Put repeated parts such as tiles and bricks into one mesh with bmesh or real.join.`,
  face: `Human face modeling
Treat the face as anatomy, not a collection of primitive decorations. Work at a consistent real-world scale and keep a saved blockout before detail.
1. Establish cranial mass, jaw angle, chin projection, cheekbones, brow ridge and forehead as one readable silhouette. Compare front, profile and three-quarter views. The face must read correctly without eyes or materials.
2. Build eye sockets into the brow and cheek transition. Place eyeballs symmetrically but do not force identical eyelids: upper lids overlap the globe, lower lids support it, and both follow the eyeball curvature. Add inner and outer canthi, tear duct, lid margin and a shallow upper-lid crease.
3. Model each eye as layered geometry: sclera, limbal boundary, iris with radial color variation, pupil, corneal dome and restrained catchlights. Keep the pupil aligned with gaze. Avoid flat disks floating in front of the eyeball.
4. Shape the nose from bridge, radix, tip, alar wings, columella and recessed nostrils. Blend the wings into the cheeks; check the underside and profile.
5. Shape the mouth region before adding lips: philtrum, upper and lower muzzle planes, mouth opening and chin pad. Make upper and lower lips separate curved volumes with a clear border and corner transitions. If teeth are visible, make a coherent dental arch rather than a flat white strip.
6. Build ears with helix, antihelix, concha, tragus and lobe. Their angle and height must match the head in side and front views.
7. Add brows, lashes and hair only after the underlying forms work. Use grouped strands with flow and taper, not a solid helmet or a painted eyebrow.
8. Use clean, evenly spaced topology around eyelids, nostrils and lips. Keep supporting loops close to creases, avoid poles at corners, and test expressions or jaw movement before microdetail.
9. Materials: skin has broad subtle color variation and roughness variation; lips are slightly smoother; eyes are glossy but not mirror-like; cornea catches light without obscuring iris detail. Use soft neutral lighting and inspect close-ups.
10. Quality gate: inspect front, profile, three-quarter, top-down and close-up. Check symmetry, intersections, open seams, flipped normals, shading pinches and eye gaze. Fix silhouette and anatomy before pores or wrinkles.`,
  eyes: `Detailed realistic eye construction
Build eyes as a complete anatomical assembly embedded in the head. Never represent a realistic eye as a painted dot or a single sphere.
1. Create the socket first: brow ridge above, cheek support below, inner corner near the nose and outer corner following the eye line. The socket must visibly recess into the face.
2. Fit a spherical eyeball into the socket. The visible opening should expose only the needed portion of the globe; do not let the eyeball float outside the lids.
3. Add a sclera with a slightly warm off-white material, not pure white. Add a thin limbal ring at the iris boundary, then an iris surface with radial fibers, subtle crypts and a darker outer ring. Keep variation fine and directional.
4. Place a dark pupil centered on the actual gaze direction. The pupil must sit behind the corneal surface. Keep left and right gaze vectors consistent unless an intentional expression requires otherwise.
5. Add a shallow transparent corneal dome over iris and pupil. Its highlight should come from scene lighting; avoid oversized white highlight spheres. If transparent materials are limited, use a subtle glossy dome and one restrained catchlight.
6. Form upper and lower eyelids as curved strips that wrap the globe. The upper lid is fuller and overlaps more of the iris; the lower lid has a softer rim. Add inner and outer canthi, a small tear duct and a crease above the upper lid.
7. Add a waterline and subtle tear meniscus only if the renderer can show it cleanly. Add lashes as fine tapered curves along the upper lid, sparse on the lower lid. Brows follow the brow bone with grouped hair direction.
8. Test blinking and gaze by posing lids and eyeballs independently. Check the eye from front, side and three-quarter views; confirm both eyes share a believable focal target.
9. Keep topology dense only where curvature needs it. Use smooth shading, clean loops around the lid opening and no intersecting eyelid surfaces. Inspect reflections under neutral studio lighting.`,
  sculpt: `Professional sculpt workflow
Use sculpting to establish form and anatomy, not to hide weak topology or proportions.
1. Start with a clean, sufficiently subdivided base mesh. Save a duplicate before remeshing or destructive edits. Increase resolution only when the current surface cannot hold the feature you are sculpting.
2. Work in passes: primary masses, secondary planes and folds, then tertiary pores and fine marks. Do not add microdetail until silhouette and proportions pass inspection.
3. Use Draw and Clay for primary volume, Inflate for controlled fullness, Crease for deliberate folds, Sharp for narrow definition, Flatten and Scrape for planes, Pinch for tightening forms, Grab for silhouette edits, Smooth for cleanup and Mask to protect regions.
4. Use symmetry for the initial anatomy and turn it off for natural asymmetry. Keep brush radius proportional to the feature. Use low strength for eyelids, lips, fingers and other small forms.
5. Protect boundaries and thin features when smoothing. Do not smooth across eyelid rims, nostril openings, lip seams or garment edges. Avoid repeated smoothing that shrinks the whole form.
6. Inspect silhouette from front, side and three-quarter after each major pass. Use a grazing light to reveal lumps and pinching.
7. Separate distinct materials and parts when they need independent movement: eyeballs, teeth, tongue, hair shells, clothing and accessories.
8. Before finishing, inspect non-manifold edges, holes, self-intersections, stretched polygons and uneven density. Retopologize deforming areas before rigging.`,
  topology: `Production mesh topology and cleanup
1. Choose topology for the final use: evenly spaced quads for deforming characters, support loops around hard edges, and controlled triangulation only where it cannot distort.
2. Keep edge flow around eyes, mouth, shoulders, elbows, wrists, hips, knees and fingers. Loops should follow the shape and deformation, not merely create a dense grid.
3. Use Mirror while building symmetrical forms, then apply or preserve it according to the editing workflow. Check the center seam for doubled or unwelded vertices.
4. Use bevels and support loops for hard-surface edges; avoid excessive bevel segments on tiny details. Keep consistent widths and avoid overlapping bevels.
5. Inspect face orientation, normals, boundary edges, loose vertices, duplicate points, zero-area faces and self-intersections. Repair only after making a backup.
6. Unwrap UVs with seams hidden in natural boundaries. Keep texel density consistent across adjacent parts; avoid stretching around eyes, lips, fingers and curved surfaces.
7. Test subdivision at the intended level. Look for pinching, poles at high-curvature corners, uneven highlights and silhouette shrinkage.
8. For rigged characters, test extreme but plausible poses before adding final materials. Fix deformation topology at the joint rather than hiding it with clothing.`,
  materials: `Realistic material and skin look development
1. Match material response before adding texture. Use roughness to control highlight width, metallic only for actual metals, and restrained specular response for skin and fabric.
2. Skin needs broad low-frequency color variation, subtle roughness breakup and very fine pore detail. Avoid uniform high-contrast noise, which makes skin look damaged or synthetic.
3. Keep lips slightly smoother than surrounding skin; eye sclera warm off-white; iris detailed; cornea glossy; hair highlights narrow and directional; cloth roughness depends on weave.
4. Use separate material regions for skin, lips, wetline, eyes, teeth, nails, hair and garments. Avoid material boundaries cutting across visible anatomy.
5. Use soft key light, gentle fill and a rim light. Inspect under neutral lighting before dramatic color grading; strong colored light can hide bad geometry.
6. Use texture scale based on real dimensions. Pores must remain much smaller than wrinkles and facial folds. Keep bump amplitude subtle.
7. Validate from close-up and full-body distance. A material that looks good close up may become noisy at normal viewing distance.`,
  human: `Realistic human characters
Start with real proportions. Call real.proportions('person') and use the measurements as a guide, then establish the full-body silhouette in front, side and three-quarter views before detailing. Build a believable anatomy pass first: rib cage, pelvis, spine, shoulders, neck, upper/lower arms, hands, thighs, knees, calves and feet. Avoid mannequin-like cylinders; each transition needs anatomical volume and clean silhouette changes.
1. Head blockout: build the cranium, jaw, cheekbones, brow ridge, chin and neck as a coherent head form. Check the head from front, profile and three-quarter views. The jaw must transition naturally into the neck; do not leave a sphere sitting on a neck.
2. Eyes are a complete assembly, never two painted dots: shape a recessed socket; place a separate eyeball; add a limbal ring, iris surface with radial variation, dark pupil, subtle corneal bulge and small catchlights. Build upper and lower eyelids as curved strips that follow the eyeball surface, with thicker upper lids, inner and outer corners, tear duct and a natural crease above the upper lid. Add brows with individual grouped hairs and restrained lashes along the lid edge. Check gaze direction and bilateral alignment from front and three-quarter views.
3. Nose: create a continuous bridge, tip, alar wings, columella and two recessed nostrils. Avoid a simple cone. The nose must blend into the brow and cheeks.
4. Mouth: make upper and lower lips separate shaped volumes with a clear vermilion border and mouth seam. Add a mouth cavity behind them; when visible, include gums, individually shaped teeth and tongue. Check the lips in profile, not only from the front.
5. Ears: build the outer helix, antihelix, concha, tragus and lobe; make the opening visibly recessed. Attach them at the correct height and angle.
6. Skin and microdetail: use restrained layered color variation, subtle pores, fine roughness variation and small creases around eyelids, nose, lips, knuckles and forehead. Keep pores much smaller than wrinkles. Avoid uniform noise, deep random bumps or exaggerated lines. If the renderer supports subsurface scattering, use it subtly; otherwise rely on soft lighting, roughness and layered color.
7. Hair: create a scalp cap that follows the skull, then layered clumps and directional strands. Separate hairline, sideburns, brows and facial hair. Avoid a single smooth helmet shape. Keep strand geometry grouped efficiently.
8. Hands and feet: separate palm, back of hand, thumb and fingers with correct knuckles and tapered segments; build nails as small plates. Feet need heel, arch, ball and toes, not a single shoe-shaped lump.
9. Clothing: make garments as their own shells with thickness, seams, hems, collars, cuffs, folds at joints and believable material roughness. Keep skin and clothing separate so the rig can deform them correctly.
10. Finish: use clean topology around eyes, mouth, shoulders, elbows, knees and fingers; inspect for intersections, holes and pinching. Create a named skeleton with clavicles, upper/lower arms, hands, fingers, spine, neck, head, thighs, shins, feet and toes. Weight the mesh, pose it, and inspect deformation at shoulders, elbows, wrists, hips and knees. Take front, profile, three-quarter and close-up screenshots. Fix visible defects before adding more microdetail.
Build in passes: silhouette and proportions, facial planes, eye and mouth assemblies, hair and clothing, materials, then microdetail. Do not spend time on pores while the anatomy or eye placement is still wrong.`,
  rigging: `Character rigging and deformation
1. Build the skeleton from the pelvis outward: root, pelvis, spine chain, chest, neck, head, clavicles, upper arms, forearms, hands, fingers, thighs, shins, feet and toes.
2. Keep every child bone connected to its parent at the actual joint. Name bones consistently and use left/right suffixes.
3. Place joints inside the mesh, not on its surface. The shoulder sits inside the shoulder mass; elbows and knees follow their hinge direction.
4. Weight the mesh so nearby connected bones share influence smoothly. Keep unrelated limbs from pulling each other across the torso.
5. Test a neutral pose first, then shoulder raise, elbow bend, wrist turn, hip flex, knee bend and ankle rotation. Inspect the silhouette and volume at each joint.
6. Correct topology and weights where the mesh collapses, pinches or stretches. Do not hide bad deformation with oversized clothing.
7. Keep clothing and accessories separate when they need independent weights or rigid attachment. Share the body rig where appropriate.
8. Save a rest pose and test both mirrored and asymmetric poses before animation.`,
  animation: `Animation and timeline workflow
1. Start from a clean rest pose and decide the action's timing before adding keys. Use a consistent frame rate and keep the clip length deliberate.
2. Block the major poses first: contact, passing, extreme and recovery. Use stepped or linear timing while the motion is being designed.
3. Add secondary motion only after the main body reads clearly: head follow-through, hands, feet, cloth and accessories.
4. Rotate limbs around real joints. Keep feet planted during contact and avoid sliding by matching root travel to stride length.
5. Use ease-in/ease-out for natural acceleration. Reserve sharp cuts and holds for intentional beats.
6. For loops, compare the first and last pose and velocity. Make the cycle close without a visible pop.
7. Inspect from front, side and three-quarter views. Check ground contact, intersections, balance and silhouette.
8. Add sound cues after timing is stable, then render a short preview and inspect the whole clip.`,
  uv: `UV mapping and texture workflow
1. Apply or account for object scale before unwrapping. Keep the model's real proportions and avoid accidental non-uniform texture stretch.
2. Put seams along hidden edges, underside boundaries, garment seams and natural material transitions. Avoid placing seams across the center of a face or other focal surface.
3. Unwrap separate material islands logically. Keep texel density consistent between parts that appear together.
4. Rotate and pack islands with a clear margin. Avoid overlaps unless mirrored texture reuse is intentional.
5. Inspect a checker pattern from close-up and normal viewing distance. Correct stretched areas around curved forms, joints and narrow features.
6. Use procedural patterns for broad material identity, then add restrained color and roughness variation. Keep bump scale appropriate to real-world size.
7. Test under neutral lighting before approving the material. Metallic response belongs on metal, not skin, rubber or ordinary fabric.`,
  studio: `Studio scene and workspace workflow
1. Keep the scene organized with clear object names and logical collections for body, details, materials, rig, lights and cameras.
2. Separate modeling, sculpting, material, rigging and animation tasks into focused workspaces while preserving one shared scene.
3. Use the outliner to select and isolate objects; hide helpers and references without deleting them.
4. Keep transforms intentional. Set origins and pivots at useful joints or mechanical hinges before rigging and animation.
5. Use snapping and consistent increments for hard-surface alignment. Use local axes for parts built in their own orientation.
6. Save camera views for front, side, three-quarter and detail inspection. Use neutral lighting to judge geometry and materials.
7. Keep a clean undo history and save checkpoints before destructive remesh, topology replacement or large script runs.
8. Before delivery, check missing references, invalid meshes, loose geometry, material assignments, rig deformation and animation playback.`,
  creature: `Animals and non-human creatures
Use the sculpt op for the body, not python: one sculpt of 40 to 90 shapes at detail 150 to 180 where the device can handle it. For a human character, read the human guide instead.
1. Measure first: heads tall for a person, shoulder height and body length for an animal. Draw the skeleton in your mind, then lay muscles over it: ribcage, belly tucked up behind it, hips, shoulder blades, thigh, a thin shin, the heel high off the ground on dogs, cats and horses.
2. Head: skull, brow, cheek, muzzle, jaw as separate shapes, eye sockets cut in, nostrils and mouth cut. Eyes are separate glossy balls with an iris, pupil, a wet rim and lids from the sculpt. Teeth, tongue, claws and horns are lofts and sweeps that taper.
3. Break the symmetry: turn the head, shift the weight, stagger the feet.
4. Colors with Paint shapes, then fur, scales or bumps.
5. Large folds before small wrinkles. Wings: arm bones, long fingers, and a thin sheet between them that sags.
6. Give it bones with rig, named for what they are, and use act for walking, running and breathing. Look at it from the side at several times.`,
  weapon: `Props, tools and machines
Think about how it was made: milled blocks have small even bevels, cast parts are rounded with parting lines, sheet metal is thin with folded edges and pressed ribs, wood shows grain and worn corners, plastic has seams and screws.
1. Build it from the parts it can be taken apart into, each with its own material. Leave 1 to 2 mm gaps between them.
2. Bevel every hard edge. Vary it: 0.5 mm on steel, 3 mm on castings.
3. Three sizes of detail: the silhouette, then parts a hand could grab, then screws, knurling, labels, vents and wear. Leave calm areas between busy ones.
4. Grips fit a hand: 3 to 4 cm thick, 10 to 12 cm long.
5. Blades are lofts with a real edge, a fuller and a tang; gears need teeth that mesh; hoses and cables sag and end in fittings with clamps.
6. Use real.lathe for anything turned, real.plate with holes for brackets, real.around for bolt circles.`,
  furniture: `Furniture and interiors
Seat 0.45 high, table 0.75, worktop 0.9, wardrobe 2.0 to 2.3, bed 0.5, sofa 0.85 deep.
1. Wood: separate boards with 1 mm gaps, 2 to 3 mm bevels, legs that taper, rails and joints under the top, grain along each board.
2. Cushions: real.blob with power 4, or a loft that bulges, with piping as a sweep along the seam, a zip, buttons pulled in, and folds from a sheet with small waves. Never a plain box.
3. Metal frames are sweeps with rounded corners and feet with rubber pads.
4. Drawers and doors have gaps, handles, hinges and thickness. Leave one a little open.
5. Rooms need skirting, sockets, curtains with folds, a rug with thickness, books of different sizes, plants, cables and warm lamps.`,
  nature: `Trees, rocks and landscapes
1. Ground is a real.sheet with several sizes of waves: wide hills, middle bumps, small roughness. Flatten paths and shores.
2. A trunk flares into roots and its branches are sweeps that taper: each child is 0.6 to 0.7 as thick, leaves at 30 to 60 degrees, and droops under its weight. Three or four levels. Leaves are small bent planes in one mesh, thousands of them in clumps with gaps where sky shows.
3. Rocks: sculpt with cuts by turned boxes for flat faces, then bumps. Group a big one, some middle ones and many small ones, partly buried.
4. Use scatter for grass, stones and flowers, with sizes from 0.6 to 1.4, denser near trees and water.
5. Water is a flat glossy sheet slightly below the shore, with foam and wet darker ground at its edge.
6. Set lighting to a low sun, such as 17.0, so shapes show.`,
};
