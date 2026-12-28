// Code shared by the radiator thermostats E1 and W600 (herdsman's src/lib/lumi.ts).
// Scripts use it with `import "trv";`.

// trv.decodeFirmwareVersionString(value): `[25, 8, 0, 0]` (little endian) is 0.0.0_0825, after
// Aqara's versions (https://www.aqara.com/en/version/radiator-thermostat-e1)
fn firmware_version(value) {
    let digits = `${(value >> 16) & 0xff}${(value >> 8) & 0xff}${value & 0xff}`;
    "0.0.0_" + `${parse_int(digits)}`.pad_start(4, "0")
}
