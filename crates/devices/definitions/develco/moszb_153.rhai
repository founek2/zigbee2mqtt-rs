// Develco MOSZB-153 — Motion sensor 2 pet
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "MOSZB-153").
// The occupancy timeout and the LED control need firmware 2 or later.
import "local";

device(#{
    zigbee_model: ["MOSZB-153"],
    model: "MOSZB-153",
    vendor: "Develco",
    description: "Motion sensor 2 pet",
    white_label: [
        #{ vendor: "Frient", model: "MOSZB-153", description: "Motion Sensor 2 Pet" },
    ],
    ota: true,
    endpoints: #{ "default": 35 },

    exposes: |device, options| {
        if is_dummy_device(device) || local::firmware_at_least(device.sw_build_id, 2) {
            return [local::occupancy_timeout_expose(), local::led_control_expose()];
        }
        []
    },

    from_zigbee: [local::fz_led_control(), local::fz_occupancy_timeout()],
    to_zigbee: [local::tz_led_control(), local::tz_occupancy_timeout()],

    extend: [
        develco::gen_basic_cluster(),
        develco::ias_zone_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(),
        illuminance(#{ reporting: #{ min: 60, max: 3600, change: 500 } }),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
    ],

    configure: [zcl::computed(|meta| {
        if !local::firmware_at_least(meta.device.sw_build_id, 2) { return []; }
        [
            zcl::read("ssIasZone", ["develcoAlarmOffDelay"], local::develco(35)),
            zcl::read("genBasic", ["develcoLedControl"], local::develco(35)),
        ]
    })],
});
