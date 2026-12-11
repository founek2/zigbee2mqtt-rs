// MySmartHouse msh.pzem.dc — MSH 9-30V, 50-300A DC Power Meter
// Port of the zigbee-herdsman-converters definition (src/devices/msh.ts, "msh.pzem.dc").
// In this folder for the ptvo converters of custom_devices_diy.ts (devices/custom_devices_diy/base).

import "local";

device(#{
    zigbee_model: ["msh.pzem.dc"],
    model: "msh.pzem.dc",
    vendor: "MySmartHouse",
    description: "MSH 9-30V, 50-300A DC Power Meter",
    endpoints: #{ l2: 2, l3: 3, action: 1, l5: 5 },
    multi_endpoint: true,

    exposes: [
        e::numeric("val1", access::STATE).with_description("Voltage").with_endpoint("l2"),
        e::numeric("val2", access::STATE).with_description("Current").with_endpoint("l2"),
        e::numeric("val3", access::STATE).with_description("Power").with_endpoint("l2"),
        e::numeric("val5", access::STATE).with_description("Energy").with_endpoint("l2"),
        e::numeric("l5", access::STATE).with_label("Uptime").with_unit("s").with_description("Uptime (seconds)"),
    ],

    from_zigbee: [local::fz_ptvo_analog_input(), local::fz_ptvo_switch_uart()],
    to_zigbee: [local::tz_ptvo_analog_input(), local::tz_ptvo_switch_uart()],
});
