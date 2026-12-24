// Develco MOSZB-140 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "MOSZB-140").
// The occupancy timeout needs firmware 3 or later, the LED control 4 or later.
import "local";

device(#{
    zigbee_model: ["MOSZB-140", "GWA1511_MotionSensor"],
    model: "MOSZB-140",
    vendor: "Develco",
    description: "Motion sensor",
    ota: true,
    endpoints: #{ "default": 35 },

    exposes: |device, options| {
        let exposes = [e::occupancy()];
        if is_dummy_device(device) || local::firmware_at_least(device.sw_build_id, 3) {
            exposes.push(local::occupancy_timeout_expose());
        }
        exposes.push(e::tamper());
        exposes.push(e::battery_low());
        if is_dummy_device(device) || local::firmware_at_least(device.sw_build_id, 4) {
            exposes.push(local::led_control_expose());
        }
        exposes
    },

    from_zigbee: [fz::ias_occupancy_alarm_1(), local::fz_led_control(), local::fz_occupancy_timeout()],
    to_zigbee: [local::tz_led_control(), local::tz_occupancy_timeout()],

    extend: [
        develco::gen_basic_cluster(),
        develco::ias_zone_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(#{ reporting: #{ min: 60, max: 3600, change: 100 } }),
        illuminance(#{ reporting: #{ min: 300, max: 3600, change: 100 } }),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],

    // after readGenBasicPrimaryVersions, which sets the software build ID
    configure: [zcl::computed(|meta| {
        let actions = [];
        if local::firmware_at_least(meta.device.sw_build_id, 3) {
            actions.push(zcl::read("ssIasZone", ["develcoAlarmOffDelay"], local::develco(35)));
        }
        if local::firmware_at_least(meta.device.sw_build_id, 4) {
            actions.push(zcl::read("genBasic", ["develcoLedControl"], local::develco(35)));
        }
        actions
    })],
});
