// DIYRuZ DIYRuZ_Zintercom — Matrix intercom auto opener
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_Zintercom").

import "local";

device(#{
    zigbee_model: ["DIY_Zintercom"],
    model: "DIYRuZ_Zintercom",
    vendor: "DIYRuZ",
    description: "Matrix intercom auto opener",

    exposes: [
        e::enum_("state", access::STATE, ["idle", "ring", "talk", "open", "drop"]).with_description("Current state"),
        e::enum_("mode", access::ALL, ["never", "once", "always", "drop"]).with_description("Select open mode"),
        e::binary("sound", access::ALL, "ON", "OFF").with_description("Enable or disable sound"),
        e::numeric("time_ring", access::ALL).with_unit("sec").with_description("Time to ring before answer").with_value_min(0).with_value_max(600),
        e::numeric("time_talk", access::ALL).with_unit("sec").with_description("Time to hold before open").with_value_min(0).with_value_max(600),
        e::numeric("time_open", access::ALL).with_unit("sec").with_description("Time to open before end").with_value_min(0).with_value_max(600),
        e::numeric("time_bell", access::ALL).with_unit("sec").with_description("Time after last bell to finish ring").with_value_min(0).with_value_max(600),
        e::numeric("time_report", access::ALL).with_unit("min").with_description("Reporting interval").with_value_min(0).with_value_max(1440),
        e::battery(),
    ],

    from_zigbee: [
        fz::battery(),
        // fzLocal.diyruz_zintercom_config
        #{ cluster: "closuresDoorLock", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               if d.state != () {
                   let s = local::nth(["idle", "ring", "talk", "open", "drop"], d.state);
                   if s != () { result.state = s; }
               }
               if d.mode != () {
                   let m = local::nth(["never", "once", "always", "drop"], d.mode);
                   if m != () { result.mode = m; }
               }
               if d.sound != () { result.sound = on_off(d.sound); }
               if d.timeRing != () { result.time_ring = d.timeRing; }
               if d.timeTalk != () { result.time_talk = d.timeTalk; }
               if d.timeOpen != () { result.time_open = d.timeOpen; }
               if d.timeBell != () { result.time_bell = d.timeBell; }
               if d.timeReport != () { result.time_report = d.timeReport; }
               result
           } },
    ],
    to_zigbee: [
        // tzLocal.diyruz_zintercom_config
        #{ key: ["mode", "sound", "time_ring", "time_talk", "time_open", "time_bell", "time_report"],
           convert_set: |key, value, meta| {
               let c = "closuresDoorLock";
               switch key {
                   "mode" => local::write_setting(c, 81, "enum8", key, value, #{ never: "0", once: "1", always: "2", drop: "3" }),
                   "sound" => local::write_setting(c, 82, "bool", key, value, ()),
                   "time_ring" => local::write_setting(c, 83, "uint8", key, value, ()),
                   "time_talk" => local::write_setting(c, 84, "uint8", key, value, ()),
                   "time_open" => local::write_setting(c, 85, "uint8", key, value, ()),
                   "time_bell" => local::write_setting(c, 87, "uint8", key, value, ()),
                   "time_report" => local::write_setting(c, 86, "uint8", key, value, ()),
               }
           },
           convert_get: |key, meta| [
               zcl::read("closuresDoorLock", ["mode", "sound", "timeRing", "timeTalk"]),
               zcl::read("closuresDoorLock", ["timeOpen", "timeBell", "timeReport"]),
           ] },
    ],

    extend: [
        custom_cluster("closuresDoorLock", 257, #{ "state": #{ id: 80, type: 48 }, "mode": #{ id: 81, type: 48, write: true }, "sound": #{ id: 82, type: 16, write: true }, "timeRing": #{ id: 83, type: 32, write: true }, "timeTalk": #{ id: 84, type: 32, write: true }, "timeOpen": #{ id: 85, type: 32, write: true }, "timeReport": #{ id: 86, type: 32, write: true }, "timeBell": #{ id: 87, type: 32, write: true } }),
    ],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", [
            #{ attribute: "batteryPercentageRemaining", min: 0, max: 3600, change: 0 },
            #{ attribute: "batteryVoltage", min: 0, max: 3600, change: 0 },
        ], #{ endpoint: 1 }),
        zcl::report("closuresDoorLock", "state", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
