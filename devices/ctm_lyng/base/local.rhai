// Converters local to herdsman's src/devices/ctm.ts (`fzLocal`) that several definitions share.
// Scripts use them with `import "local";` as `local::fz_ctm_water_leak_alarm()`.

// fzLocal.ctm_water_leak_alarm: the zone status of a notification (`zonestatus`) or a report
// (`zoneStatus`): bit 0 active water leak, bit 1 water leak, bit 3 battery low
fn fz_ctm_water_leak_alarm() {
    #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification", "attributeReport"],
       convert: |msg, meta| {
           let z = if "zonestatus" in msg.data { msg.data.zonestatus } else { msg.data.zoneStatus ?? 0 };
           #{ active_water_leak: (z & 1) > 0, water_leak: (z & (1 << 1)) > 0, battery_low: (z & (1 << 3)) > 0 }
       } }
}
