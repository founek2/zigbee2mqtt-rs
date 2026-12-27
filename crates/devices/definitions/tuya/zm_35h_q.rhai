// Tuya ZM-35H-Q — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZM-35H-Q").
// legacy.fz.ZM35HQ_battery in Rhai: the first datapoint of a message.

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TZ3040_fwxuzcf4" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3040_msl6wxk9" },
    ],
    model: "ZM-35H-Q",
    vendor: "Tuya",
    description: "Motion sensor",
    white_label: [
        #{ vendor: "Aubess", model: "40ZH-O", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3040_msl6wxk9" }] },
    ],

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
        e::enum_("sensitivity", access::ALL, ["low", "medium", "high"]).with_description("PIR sensor sensitivity"),
        e::enum_("keep_time", access::ALL, [30, 60, 120]).with_description("PIR keep time in seconds"),
    ],

    from_zigbee: [
        fz::ias_occupancy_alarm_1(),
        fz::battery(),
        local::fz_zm35hq_attr(),
        #{ cluster: "manuSpecificTuya", types: ["commandDataReport"],
           convert: |msg, meta| {
               let dp_value = msg.data.dpValues[0];
               if dp_value.dp == 4 { #{ battery: tuya::dp_value(dp_value) } }
           } },
    ],
    to_zigbee: [local::tz_zm35hq_attr()],

    extend: [
        quirk_checkin_interval(15000),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
