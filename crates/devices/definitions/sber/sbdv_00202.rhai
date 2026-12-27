// Sber SBDV-00202 — Smart Wall Socket
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00202").

import "local";
import "legacy";

device(#{
    fingerprint: [
        #{ model_id: "SBDV-00202", manufacturer_name: "SDevices" },
    ],
    model: "SBDV-00202",
    vendor: "Sber",
    description: "Smart Wall Socket",
    ota: true,

    exposes: [
        e::binary("emergency_overvoltage", access::STATE, true, false).with_description("Overvoltage alarm is triggered").with_category("diagnostic"),
        e::binary("emergency_undervoltage", access::STATE, true, false).with_description("Undervoltage alarm is triggered").with_category("diagnostic"),
        e::binary("emergency_overcurrent", access::STATE, true, false).with_description("Overcurrent alarm is triggered").with_category("diagnostic"),
        e::binary("emergency_overheat", access::STATE, true, false).with_description("Overheat alarm is triggered").with_category("diagnostic"),
    ],

    from_zigbee: [legacy::fz_emergency_shutoff_state()],

    extend: [
        local::sdevices_cluster(),
        local::ha_diagnostic_cluster(),
        identify(),
        local::device_temperature(),
        on_off(#{ power_on_behavior: true, configure_reporting: false }),
        local::child_lock(),
        local::electricity_meter(),
        local::led_indicator_settings(),
        local::emergency_shutoff_recovery(),
        local::upper_voltage_threshold(),
        local::lower_voltage_threshold(),
        local::upper_current_threshold(),
        local::temperature_threshold(10, 100),
        local::device_info(),
    ] + local::device_custom_diagnostic(1, 1),

    configure: [
        zcl::read("genBasic", ["serialNumber"], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", ["childLock", "rmsVoltageMv", "rmsCurrentMa", "activePowerMw"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", ["ledIndicatorOnEnable", "ledIndicatorOnH", "ledIndicatorOnS", "ledIndicatorOnB",
            "ledIndicatorOffEnable", "ledIndicatorOffH", "ledIndicatorOffS", "ledIndicatorOffB"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", ["upperVoltageThreshold", "lowerVoltageThreshold", "upperCurrentThreshold", "upperTempThreshold"], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSDevices", #{ endpoint: 1 }),
        zcl::bind("haDiagnostic", #{ endpoint: 1 }),
    ],
});
