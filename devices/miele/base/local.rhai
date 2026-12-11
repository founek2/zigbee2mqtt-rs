// Miele induction hobs (miele.ts): the zone records of attribute 0x0020 of cluster 0xfd02

const MODES = ["off", "normal", "twin_booster_1", "twin_booster_2", "keep_warm", "keep_warm_plus",
               "tempcontrol_fry_1", "tempcontrol_fry_2", "tempcontrol_fry_3", "tempcontrol_simmer", "unknown"];

// decodeZone: state, power and mode of zone `id` (records of 3 bytes from 8, programs from 56)
fn decode_zone(data, id, max_power) {
    let raw = data[8 + id * 3];
    let flags = data[9 + id * 3];
    let program = data[56 + id];
    let fry = switch program & 0xef { 7 => "tempcontrol_fry_1", 8 => "tempcontrol_fry_2", 9 => "tempcontrol_fry_3" };
    if fry != () { return #{ state: "ON", power: 0, mode: fry }; }
    if program == 4 { return #{ state: "ON", power: 0, mode: "tempcontrol_simmer" }; }
    if raw == 110 { return #{ state: "ON", power: 0, mode: if program == 2 { "keep_warm_plus" } else { "keep_warm" } }; }
    if (flags & 0x80) != 0 { return #{ state: "ON", power: max_power, mode: "twin_booster_2" }; }
    if (flags & 0x40) != 0 { return #{ state: "ON", power: max_power, mode: "twin_booster_1" }; }
    if raw >= 1 && raw <= 17 && (raw & 1) == 1 { return #{ state: "ON", power: (raw + 1) / 2, mode: "normal" }; }
    if raw == 0 || raw == 101 || raw == 102 || raw == 103 { return #{ state: "OFF", power: 0, mode: "off" }; }
    #{ state: "ON", power: 0, mode: "unknown" }
}

// fzLocal.mieleFD02 of KM6839 (4 zones of power 0..9): aggregateZones and each zone
fn fz_km6839() {
    #{ cluster: "64770", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let data = msg.data["32"];
           if type_of(data) != "array" || data.len() < 60 { return (); }
           let max_power = 9;
           let zones = [];
           for id in 0..4 { zones.push(decode_zone(data, id, max_power)); }
           let sum = 0.0;
           let maximum = 0.0;
           let active = 0;
           for z in zones {
               let p = z.power * 1.0 / max_power;
               sum += p;
               if p > maximum { maximum = p; }
               if z.state == "ON" { active += 1; }
           }
           let average = sum / zones.len();
           let result = #{ zone_count: zones.len(), active_zones: active,
                           hob_power: math_round(100.0 * average),
                           extractor_demand: math_round(100.0 * (0.5 * average + 0.5 * maximum)) };
           for id in 0..4 {
               let z = zones[id];
               result[`zone_${id}_state`] = z.state;
               result[`zone_${id}_power`] = z.power;
               result[`zone_${id}_mode`] = z.mode;
           }
           result
       } }
}
