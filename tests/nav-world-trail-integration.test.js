'use strict';
// Real decoder -> accepted Walk path -> follower -> renderer, with client mocks only.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const B = require('../tools/lib/nav/bake');
const { runAddon } = require('./helpers/lua');
const encoded = B.encodeLeg({ pts: [[0, 0, 10], [0, -200, 30]], cls: [0], floor: [0], tail: 0,
 strip: Array.from({ length: 100 }, (_, i) => 10 + i * 0.25) });
const files = ['Core/Init.lua', 'Nav/Nav.xml', '../HopHopQuest_GroundTrail/Looks.lua',
 'Maps/RouteSparkle.lua', '../HopHopQuest_GroundTrail/Math.lua', '../HopHopQuest_GroundTrail/Terrain.lua', '../HopHopQuest_GroundTrail/Render.lua'];

test("the arrow and ground trail follow the player's waypoint without writing a pin", () => {
 const [out] = runAddon({
  // Load the trail stub last for its native pin and its guards against waypoint writes.
  stubs: ['stub_nav.lua', 'stub_world_trail.lua'],
  addons: [{ name: 'HopHopQuest', files }],
  login: true,
  script: `
local N,nav,W,R=HopHopQuest.Nav,stub.nav,stub.worldTrail,HopHopQuest.WorldTrail.Render
nav.place(W.px,W.py)
HopHopQuest.Set("nav.followBlizzard",true)
HopHopQuest.Set("nav.blizzardWaypoint",true)
HopHopQuest.Set("nav.worldTrail",true)
stub.advance(2.1)
W.pin={uiMapID=9000,position=CreateVector2D(.5,.4)}
stub.fire("USER_WAYPOINT_UPDATED")
stub.advance(.2)
local pts=N.GetRouteGeometry().legs[1].pts
emit({goal=pts[#pts],arrow=N.arrow.frame:IsShown(),distance=N.GetDistance(),
 painted=R.GroundFrame().used>0,source=R.Probe().heightSource,owned=N.bridges.OwnsPin(),
 writes=W.writes,errors=#HopHopQuest.Errors()})
`,
 }).emitted;
 assert.deepEqual(out, { goal: [0, 200, 0], arrow: true, distance: 190,
  painted: true, source: 'camera-estimate', owned: false, writes: 0, errors: 0 });
});

test('native accepted baked route paints and a real dynamic replacement drops its old height strip', () => {
 const [out] = runAddon({
  stubs: ['stub_world_trail.lua', 'stub_nav.lua'],
  before: `fake={calls={}}
HopHopQuest_NavEngine={
 Find=function(map,from,to,callback,opts)
  local j={map=map,from=from,to=to,callback=callback,opts=opts}
  fake.calls[#fake.calls+1]=j; return j
 end,
 Cancel=function(j) j.cancelled=true end,
 Busy=function() return false end, Available=function() return true end,
}`,
  addons: [{ name: 'HopHopQuest', files }],
  login: true,
  script: `
local N,nav,W=HopHopQuest.Nav,stub.nav,stub.worldTrail
local R=HopHopQuest.WorldTrail.Render
local guide={id="t/integration",legs={[1]=${JSON.stringify(encoded)}}}
HopHopQuest.Engine.GetGuide=function() return guide end
nav.engine.views[1]={goals={{map=9000,x=60,y=50}}}
W.facing=-math.pi/2; nav.facing=W.facing
nav.place(0,-20)
local m,x,y=nav.mapPoint(0,-200)
N.SetTarget(m,x,y,"Target"); N.Sample()
local accepted=N.walk.WorldTrail()
assert(accepted,"native navigation accepted the baked route")
HopHopQuest.Set("nav.worldTrailSight",false)
-- The painter writes no pin itself. The trail's own waypoint switch (on by default) has HopHopQuest's bridge
-- set the game's waypoint at the target while the trail is on; with that switch off nothing is written.
local writes=#nav.userWaypoints
HopHopQuest.Set("nav.worldTrailWaypoint",false)
HopHopQuest.Set("nav.worldTrail",true)
stub.advance(2.1); N.Sample(); stub.advance(.05)
local out={source=R.Probe().heightSource,along=R.Probe().sourceAlong,used=R.GroundFrame().used,searches=#fake.calls}
assert(#nav.userWaypoints==writes,"with its waypoint switch off, enabling and painting write no pin")
HopHopQuest.Set("nav.worldTrailWaypoint",true)
assert(#nav.userWaypoints==writes+2 and nav.userWaypoints[writes+1][1]=="set" and nav.userWaypoints[writes+2][1]=="track","with it on, the bridge sets the game's waypoint at the target and tracks it")
assert(N.bridges.OwnsPin(),"and that pin is HopHopQuest's own")
HopHopQuest.Set("nav.worldTrail",false)
assert(nav.userWaypoints[#nav.userWaypoints][1]=="clear" and not N.bridges.OwnsPin(),"the trail off again: the pin is cleared")
HopHopQuest.Set("nav.worldTrail",true); stub.advance(.05)
nav.place(40,-40); N.Sample()
local j=fake.calls[#fake.calls]
assert(j,"off-route native search queued")
assert(N.walk.WorldTrail()==nil,"pending search retires the actual baked binding")
j.callback({{x=40,y=-40},{x=0,y=-90},{x=0,y=-200}})
N.Sample(); stub.advance(.05)
out.replaced=R.Probe().heightSource
out.noOldHeight=R.HeightsAhead()==nil and R.Probe().floor==nil
out.fallbackUsed=R.GroundFrame().used
assert(accepted.strip[2]==10.25,"rendering/replacement did not mutate retained strip")
assert(#HopHopQuest.Errors()==0,"no swallowed integration errors")
emit(out)
`,
 }).emitted;
 assert.equal(out.source, 'baked-strip');
 assert.ok(Math.abs(out.along - 20) < 1e-6);
 assert.ok(out.used > 0, 'actual native accepted route paints');
 assert.equal(out.searches, 0, 'baked acceptance requires no dynamic search');
 assert.equal(out.replaced, 'camera-estimate');
 assert.equal(out.noOldHeight, true);
 assert.ok(out.fallbackUsed > 0, 'dynamic replacement retains visible estimate');
});
