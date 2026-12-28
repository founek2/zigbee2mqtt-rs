// SONOFF code shared by several scripts: helpers that zigbee-herdsman-converters' src/devices/sonoff.ts
// writes inline in each definition, and its `bigEndianNumericFzConvert`.

// bigEndianNumericFzConvert: the attribute arrives byte swapped
fn big_endian(name, attribute) {
    #{ from_zigbee: [#{
        cluster: sonoff::CLUSTER,
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            let v = msg.data[attribute];
            if type_of(v) == "()" { return (); }
            let r = #{};
            r[name] = ((v & 0xff) << 24) | ((v & 0xff00) << 8) | ((v >> 8) & 0xff00) | ((v >> 24) & 0xff);
            r
        },
    }] }
}

// `m.numeric` of a read-only attribute of the eWeLink cluster
fn ewelink_numeric(m) {
    m.cluster = sonoff::CLUSTER;
    m.access = "STATE_GET";
    numeric(m)
}

// `m.binary` of a channel's delayed power-on state
fn delayed_power_on_state(channel, endpoint) {
    binary(#{
        name: `delayed_power_on_state_channel_${channel}`,
        cluster: sonoff::CLUSTER,
        attribute: "delayedPowerOnState",
        description: `Delayed Power-on State(Channel ${channel})`,
        entity_category: "config",
        value_off: [false, 0],
        value_on: [true, 1],
        endpoint_name: endpoint,
    })
}

// `fzConvert` of `power`: a signed milli value in a UINT32 attribute (`signedInt32MilliToValue`)
fn fz_power() {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !("acCurrentPowerValue" in msg.data) {
                return ();
            }
            let v = msg.data.acCurrentPowerValue;
            #{ power: (if v > 0x7fffffff { v - 0x100000000 } else { v }) / 1000.0 }
        },
    }
}

// `fzConvert` of `current`
fn fz_current() {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !("acCurrentCurrentValue" in msg.data) {
                return ();
            }
            #{ current: msg.data.acCurrentCurrentValue / 1000.0 }
        },
    }
}

// `fzConvert` of `current` / `power`: the device keeps reporting them after turning off, so they
// are 0 unless the plug is ON (Koenkk/zigbee2mqtt#28470)
fn fz_zero_when_off(name, attribute) {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !(attribute in msg.data) {
                return ();
            }
            let p = #{};
            p[name] = if meta.state.state == "ON" { msg.data[attribute] / 1000.0 } else { 0 };
            p
        },
    }
}

// `m.binary` switching an overload protection on or off
fn overload_enable(name, attribute, description) {
    binary(#{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        value_on: ["ON", 1],
        value_off: ["OFF", 0],
        description: description,
        access: "ALL",
        entity_category: "config",
    })
}

// `m.numeric` of an overload threshold, in thousandths on the wire
fn overload_threshold(name, attribute, description, unit, min, max, step) {
    numeric(#{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        description: description,
        unit: unit,
        scale: 1000,
        value_min: min,
        value_max: max,
        value_step: step,
        access: "ALL",
        entity_category: "config",
    })
}

// `m.binary` / `m.enumLookup` / `m.numeric` on the TRVZB-T cluster (`customSonoffTrvzbt`)
fn trvzbt_binary(m) {
    m.cluster = "customSonoffTrvzbt";
    binary(m)
}

fn trvzbt_enum(m) {
    m.cluster = "customSonoffTrvzbt";
    enum_lookup(m)
}

fn trvzbt_numeric(m) {
    m.cluster = "customSonoffTrvzbt";
    numeric(m)
}
