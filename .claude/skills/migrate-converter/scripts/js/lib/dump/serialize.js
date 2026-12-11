'use strict';
// Values of a definition (meta, extend arguments) as JSON: functions as `{fn: source}`, Tuya
// enums as `{tuya_enum: n}`, value converters as `{vc: name}` or their factory call
// `{vc_call, args}`, exposes as `{expose: json}`, extends given as arguments
// (`tuya.combineActions([tuya.dpAction(..), ..])`) as their call `{extend, args, inner}`.
const { tuya } = require('./libs');
const { valueConverterNames } = require('./names');

const EXPOSE =
  /Numeric|Binary|Enum|Composite|Text|List|Switch|Light|Cover|Climate|Lock|Fan/;

function ser(v) {
  if (v === tuya.skip.stateOnAndBrightnessPresent) {
    return { skip: 'state_on_and_brightness_present' };
  }
  if (typeof v === 'function') return { fn: v.toString() };
  if (Array.isArray(v)) return v.map(ser);
  if (v instanceof tuya.Enum) return { tuya_enum: v.valueOf() };
  if (!v || typeof v !== 'object') return v;
  if (valueConverterNames.has(v)) return { vc: valueConverterNames.get(v) };
  // factories: tuya.valueConverter.* (no prefix) and valueConverterBasic.* (`basic.`)
  const call = v.__call;
  if (call && (!call.name.includes('.') || call.name.startsWith('basic.'))) {
    return { vc_call: call.name, args: ser(call.args) };
  }
  if (call && v.isModernExtend) {
    const inner = call.inner
      ? { inner: { name: call.inner.name, args: ser(call.inner.args) } }
      : {};
    return { extend: call.name, args: ser(call.args), ...inner };
  }
  if (v.constructor && EXPOSE.test(v.constructor.name)) {
    return { expose: JSON.parse(JSON.stringify(v)) };
  }
  const o = {};
  for (const [k, x] of Object.entries(v)) o[k] = ser(x);
  return o;
}

module.exports = { ser };
