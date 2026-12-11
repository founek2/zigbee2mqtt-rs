// MySmartHouse msh.AirQMon — MSH Air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.AirQMon").
// In this folder for the ptvo converters of custom_devices_diy.ts (devices/custom_devices_diy/base).

import "local";

device(#{
    zigbee_model: ["msh.AirQMon"],
    model: "msh.AirQMon",
    vendor: "MySmartHouse",
    description: "MSH Air quality sensor",
    endpoints: #{ l2: 2, action: 1, l3: 3, l4: 4 },
    multi_endpoint: true,

    exposes: [
        e::text("action", access::STATE_SET).with_description("button clicks or data from/to UART"),
        e::enum_("calibrate", access::STATE_SET, ["ZERO", "SPAN"]).with_description("Calibration").with_endpoint("l2"),
        e::co2(),
        e::numeric("l2", access::STATE).with_description("Error"),
        e::numeric("cpu_temperature", access::STATE).with_label("CPU temperature").with_unit("°C").with_description("Temperature of the CPU").with_property("temperature").with_endpoint("l3"),
        e::numeric("l4", access::STATE).with_description("Uptime (seconds)"),
    ],

    from_zigbee: [local::fz_ptvo_switch_uart(), fz::co2(), local::fz_ptvo_analog_input(), fz::temperature()],
    to_zigbee: [local::tz_ptvo_switch_trigger(), local::tz_ptvo_switch_uart(), #{ key: ["calibrate"], convert_set: |key, value, meta| if js_truthy(value) { [zcl::write("genAnalogInput", 85, "single", if value == "ZERO" { 0 } else { 1 })] } else { [] }, convert_get: |key, meta| [zcl::read("genAnalogInput", ["presentValue"])] }],
});
