#!/usr/bin/env node
'use strict';
// Writes herdsman's `tuya.exposes.*` (lib/tuya.ts) for each entry the Rhai `tuya::exposes::`
// module has, with the arguments herdsman's definitions pass: the fixture
// crates/devices/src/tests/fixtures/tuya_exposes.json, which the tests of
// crates/devices/src/script/modules/tuya/exposes.rs compare with ours.
//
//   node tuya-exposes.js [--out <fixture.json>]
//
// Each case is `{herdsman, rhai, exposes}`: the call in both languages and herdsman's exposes
// (a list: scheduleAllDays gives seven).
const fs = require('node:fs');
const { plain, requireDist } = require('./lib/herdsman');

const USAGE = 'usage: node tuya-exposes.js [--out <fixture.json>]';
const argv = process.argv.slice(2);
let out;
while (argv.length) {
  const a = argv.shift();
  if (a === '--out' && argv.length) out = argv.shift();
  else {
    console.error(USAGE);
    process.exit(2);
  }
}

const { exposes } = requireDist('lib/tuya.js');
const ea = requireDist('lib/exposes.js').access;

// [herdsman name, its arguments, the arguments in Rhai]
const CASES = [
  ['lightType'],
  ['lightBrightness'],
  ['lightBrightnessWithMinMax'],
  ['countdown'],
  ['switch'],
  ['selfTest'],
  ['selfTestResult'],
  ['faultAlarm'],
  ['silence'],
  ['frostProtection'],
  ['frostProtection', [' Press the pair button to cancel.'], '" Press the pair button to cancel."'],
  ['errorStatus'],
  ['scheduleAllDays', [ea.STATE_SET, '06:00/21.5 17:20/26'], 'access::STATE_SET, "06:00/21.5 17:20/26"'],
  ['scheduleAllDays', [ea.STATE, 'HH:MM/C'], 'access::STATE, "HH:MM/C"'],
  ['temperatureUnit'],
  ['temperatureCalibration'],
  ['humidityCalibration'],
  ['soilCalibration'],
  ['temperatureSampling'],
  ['soilSampling'],
  ['soilWarning'],
  ['gasValue'],
  ...['a', 'b', 'c'].flatMap((p) =>
    ['energyWithPhase', 'energyProducedWithPhase', 'voltageWithPhase', 'powerWithPhase', 'currentWithPhase', 'powerFactorWithPhase'].map(
      (name) => [name, [p], `"${p}"`],
    ),
  ),
  ['energyFlowWithPhase', ['a', ['sign']], '"a", ["sign"]'],
  ['energyFlowWithPhase', ['b', []], '"b", []'],
  ['switchType'],
  ['switchTypeCurtain'],
  ['switchTypeButton'],
  ['backlightModeLowMediumHigh'],
  ['backlightModeOffNormalInverted'],
  ['backlightModeOffOn'],
  ['indicatorMode'],
  ['indicatorModeNoneRelayPos'],
  ['powerOutageMemory'],
  ['batteryState'],
  ['doNotDisturb'],
  ['colorPowerOnBehavior'],
  ['powerOnBehavior'],
  ['switchMode'],
  ['switchMode2'],
  ['lightMode'],
  ['inchingSwitch2'],
  ['circuitBreakerFaults'],
  ['energyReset'],
  ['motorState'],
];

/** `powerWithPhase` -> `power_with_phase`; `switch` (a Rhai keyword) -> `switch_`. */
function snake(name) {
  if (name === 'switch') return 'switch_';
  return name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z])([A-Z][a-z])/g, '$1_$2').toLowerCase();
}

const fixture = CASES.map(([name, args = [], rhaiArgs = '']) => {
  const result = exposes[name](...args);
  return {
    herdsman: `${name}(${args.map((a) => JSON.stringify(a)).join(', ')})`,
    rhai: `tuya::exposes::${snake(name)}(${rhaiArgs})`,
    exposes: plain(Array.isArray(result) ? result : [result]),
  };
});
const text = `${JSON.stringify(fixture, null, 1)}\n`;
if (out) fs.writeFileSync(out, text);
else process.stdout.write(text);
