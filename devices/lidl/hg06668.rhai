// Lidl HG06668 — Silvercrest smart wireless door bell button
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06668").

device(#{
    fingerprint: [
        #{ model_id: "TS0211", manufacturer_name: "_TZ1800_ladpngdx" },
        #{ model_id: "TS0211", manufacturer_name: "_TZ1800_akzvkzqq" },
    ],
    model: "HG06668",
    vendor: "Lidl",
    description: "Silvercrest smart wireless door bell button",

    exposes: [
        e::battery(),
        e::action(["pressed"]),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::battery(), #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| {
               if already_processed(msg, meta) { return (); }
               let z = msg.data.zonestatus;
               let result = #{ tamper: (z & (1 << 2)) > 0, battery_low: (z & (1 << 3)) > 0 };
               if (z & 1) == 1 { result.action = "pressed"; }
               result
           } }],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
