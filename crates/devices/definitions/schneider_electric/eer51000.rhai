// Schneider Electric EER51000 — Wiser thermostat (RTS)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EER51000").

import "thermostat";

device(#{
    zigbee_model: ["EH-ZB-RTS"],
    model: "EER51000",
    vendor: "Schneider Electric",
    description: "Wiser thermostat (RTS)",

    exposes: [
        e::battery(),
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device"),
        e::enum_("zone_mode", access::STATE_SET, ["manual", "schedule", "energy_saver", "holiday"]).with_description("Icon shown on device displays"),
    ],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: #{ min: 3000, max: 4200 } }),
        fz::hvac_user_interface(),
        thermostat::fz_ignore_thermostat_read(),
        thermostat::wiser_smart_setpoint_command(),
        thermostat::fz_temperature(),
    ],
    to_zigbee: [
        #{ key: ["zone_mode"], convert_set: |key, value, meta| thermostat::set_zone_mode(value) },
        #{ key: ["occupied_heating_setpoint"], convert_set: |key, value, meta| thermostat::set_occupied_heating_setpoint(value) },
    ],

    extend: [
        // wiserRtsInstallCustomReadResponse
        schneider_electric::answer_wiser_reads(),
        thermostat::custom_thermostat_cluster(),
    ],

    configure: thermostat::configure_wiser(["genBasic", "genPowerCfg", "genIdentify", "genAlarms", "genOta", "hvacThermostat", "hvacUserInterfaceCfg", "msTemperatureMeasurement"]) + [
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 11 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 60, 600, 50, #{ endpoint: 11 }),
    ],
});
