// CTM Lyng AX_Valve_Controller — AX Valve Controller, water shutoff valve controller
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "AX_Valve_Controller").

import "local";

device(#{
    zigbee_model: ["AX Valve Controller"],
    model: "AX_Valve_Controller",
    vendor: "CTM Lyng",
    description: "AX Valve Controller, water shutoff valve controller",
    disable_default_response: true,

    exposes: [
        e::switch_(),
        e::water_leak(),
        e::binary("active_water_leak", access::STATE, true, false).with_description("Indicates whether there is an active water leak"),
    ],

    from_zigbee: [fz::on_off(), fz::ias_enroll(), local::fz_ctm_water_leak_alarm()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 2 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 2 }),
    ],
});
