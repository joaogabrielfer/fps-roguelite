// Rough model of "kills buy time". Kill rates are guesses, so read shapes, not exact numbers.
var Clock = (function () {
  var PLAYERS = [["Struggling", 0.6], ["Decent", 1], ["Very good", 1.5]], END = 1200;
  // Each 390 s act: three rooms (85 s fight, 20 s route with the clock stopped), then a 75 s boss.
  function phase(t) { var a = t % 390; if (t >= 1170) return "boss"; if (a >= 315) return "boss"; return a % 105 < 85 ? "room" : "route"; }
  // A decent player kills about 40 enemies in an early room and 90 in a late one.
  function rate(t) { return 0.48 + 0.6 * t / END; }
  function run(skill, o) {
    var left = o.cap, pts = [[0, left]], out = null, low = 0;
    for (var t = 0; t < END; t++) {
      var p = phase(t);
      if (p !== "route") {
        var k = rate(t) * skill * (p === "boss" ? 0.6 : 1) * (1 + 0.35 * Math.sin(t / 9) * Math.sin(t / 23));
        left += k * o.per * (o.help && left < 15 ? 2 : 1) - (1 + (o.drain - 1) * t / END) * (p === "boss" ? 0.6 : 1);
        left = Math.min(o.cap, left); if (left < 15) low++;
      }
      if (left <= 0) { out = t; pts.push([t, 0]); break; }
      if (t % 5 === 0) pts.push([t, left]);
    }
    return { pts: pts, out: out, low: low };
  }
  return { PLAYERS: PLAYERS, END: END, run: run, phase: phase };
})();
if (typeof module !== "undefined") module.exports = Clock;
