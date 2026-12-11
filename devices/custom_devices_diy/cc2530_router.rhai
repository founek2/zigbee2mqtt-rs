// Custom devices (DiY) CC2530.ROUTER — CC2530 router
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "CC2530.ROUTER").

import "local";

device(#{
    zigbee_model: ["lumi.router"],
    model: "CC2530.ROUTER",
    vendor: "Custom devices (DiY)",
    description: "CC2530 router",

    exposes: [
        e::binary("led", access::STATE, true, false),
    ],

    from_zigbee: [local::fz_cc2530_router_led(), local::fz_cc2530_router_meta()],
    to_zigbee: [local::tz_ptvo_switch_trigger()],
});
