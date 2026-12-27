// Sber SBDV-00197 — Smart Wall Switch (optional neutral wire, single button)
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00197").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "SBDV-00197", manufacturer_name: "SDevices" },
    ],
    model: "SBDV-00197",
    vendor: "Sber",
    description: "Smart Wall Switch (optional neutral wire, single button)",
    ota: true,

    extend: [
        local::sdevices_cluster(),
        local::ha_diagnostic_cluster(),
        local::gen_on_off_cluster(),
        binary(#{ name: "allow_double_click", cluster: "manuSpecificSDevices", attribute: "buttonEnableMultiClick",
            description: "Allow detection of double clicks, may introduce delay in reaction when enabled", value_on: ["ON", 1], value_off: ["OFF", 0],
            manufacturer_code: local::MANUFACTURER_CODE }),
        local::led_indicator_settings(),
        identify(),
        on_off(#{ power_on_behavior: true, configure_reporting: false }),
        local::relay_decouple(),
        action_enum_lookup(#{ cluster: "genMultistateInput", attribute: "presentValue", action_lookup: [["hold", 0], ["single", 1], ["double", 2]] }),
        local::child_lock(),
        local::device_info(),
        local::neutral_presence(),
        local::power_profile(),
        local::led_indication_type(),
    ] + local::device_custom_diagnostic(2, 1),

    configure: [
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], #{ endpoint: 1 }),
        zcl::read("genBasic", ["serialNumber"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", ["ledIndicatorOnEnable", "ledIndicatorOnH", "ledIndicatorOnS", "ledIndicatorOnB",
            "ledIndicatorOffEnable", "ledIndicatorOffH", "ledIndicatorOffS", "ledIndicatorOffB"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", ["buttonEnableMultiClick"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", ["childLock"], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genMultistateInput", #{ endpoint: 1 }),
        zcl::bind("haDiagnostic", #{ endpoint: 1 }),
    ],
});
