// ShinaSystem FAM-300Z — SiHAS Smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "FAM-300Z").

device(#{
    zigbee_model: ["FAM-300Z"],
    model: "FAM-300Z",
    vendor: "ShinaSystem",
    description: "SiHAS Smoke detector",
    ota: true,

    exposes: [
        e::binary("remote_control_permission", access::STATE, "True", "False").with_description("Indicate whether remote control is permitted or denied."),
        e::binary("force_smoke_alarm", access::STATE_SET, "ON", "OFF").with_description("Forcibly activating/deactivating smoke alarms. This command is only available when Remote control permission is True."),
        e::numeric("smoke_battery", access::STATE).with_unit("%").with_description("Remaining battery in % for smoke sensor, For reference, two batteries are used. One is for Smoke sensor, the other is for Zigbee.").with_category("diagnostic").with_value_min(0).with_value_max(100),
    ],

    from_zigbee: [
        // fzLocal.ias_zone_sensitivity: bit 0 permits remote control, bit 1 is the forced alarm
        #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let value = msg.data.currentZoneSensitivityLevel;
               if value == () { return (); }
               #{ remote_control_permission: (value & 0x01) > 0, force_smoke_alarm: (value & 0x02) > 0 }
           } },
        // fzLocal.smoke_battery: the smoke sensor's own battery, in 100 mV
        #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.batteryVoltage != () {
               #{ smoke_battery: battery_voltage_to_percentage(msg.data.batteryVoltage * 100, 2300, 3100) }
           } },
    ],
    to_zigbee: [
        // tzLocal.force_smoke_alarm: only while the cached sensitivity level permits remote control
        #{ key: ["force_smoke_alarm"],
           convert_set: |key, value, meta| {
               let level = cluster_attribute_value(1, "ssIasZone", "currentZoneSensitivityLevel");
               // Number(undefined) & 1 is 0
               let permitted = level != () && (js_int(js_number(level)) & 1) != 0;
               if permitted {
                   #{ actions: [zcl::write("ssIasZone", [["currentZoneSensitivityLevel", get_from_lookup(value, #{ OFF: 1, ON: 3 })]])] }
               } else {
                   #{ state: #{ force_smoke_alarm: "OFF" } }
               }
           } },
    ],

    extend: [
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1"], zone_status_reporting: true }),
        battery(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 30, 21600, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("ssIasZone", "currentZoneSensitivityLevel", 0, 7200, 1, #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["currentZoneSensitivityLevel"], #{ endpoint: 1 }),
    ],
});
