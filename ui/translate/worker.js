// Foldwing's side of the translator. It runs apart from the page, so the page stays quick.
// Messages in: { id, load: [pair, model, words, vocab] }, { id, drop: pair } or { id, pairs, texts }. Out: { id, texts } or { id, error }.
"use strict";
const names = {
  int8_prepare_a: "int8PrepareAFallback",
  int8_prepare_b: "int8PrepareBFallback",
  int8_prepare_b_from_transposed: "int8PrepareBFromTransposedFallback",
  int8_prepare_b_from_quantized_transposed: "int8PrepareBFromQuantizedTransposedFallback",
  int8_prepare_bias: "int8PrepareBiasFallback",
  int8_multiply_and_add_bias: "int8MultiplyAndAddBiasFallback",
  int8_select_columns_of_b: "int8SelectColumnsOfBFallback",
};
const config = `beam-size: 1
normalize: 1.0
word-penalty: 0
cpu-threads: 0
gemm-precision: int8shiftAlphaAll
skip-cost: true
alignment: soft
quiet: true
quiet-translation: true
max-length-break: 128
mini-batch-words: 1024
workspace: 128
max-length-factor: 2.0
`;
const models = new Map();
const engine = new Promise((ready, fail) => {
  self.Module = {
    instantiateWasm(info, accept) {
      const gemm = Object.fromEntries(Object.entries(names).map(([k, n]) => [k, (...a) => Module.asm[n](...a)]));
      fetch("bergamot-translator-worker.wasm")
        .then((r) => r.arrayBuffer())
        .then((b) => WebAssembly.instantiate(b, { ...info, wasm_gemm: gemm }))
        .then((r) => accept(r.instance))
        .catch(fail);
      return {};
    },
    onRuntimeInitialized: () => ready({ m: Module, service: new Module.BlockingService({ cacheSize: 0 }) }),
    onAbort: fail,
  };
  importScripts("bergamot-translator-worker.js");
});
const memory = (m, data, align) => {
  const a = new m.AlignedMemory(data.byteLength, align);
  a.getByteArrayView().set(new Int8Array(data));
  return a;
};
async function work({ load, drop, pairs, texts }) {
  const { m, service } = await engine;
  if (load) {
    const [pair, model, words, vocab] = load;
    const vocabs = new m.AlignedMemoryList();
    vocabs.push_back(memory(m, vocab, 64));
    models.set(pair, new m.TranslationModel(config, memory(m, model, 256), memory(m, words, 64), vocabs, null));
    return [];
  }
  if (drop) {
    models.get(drop)?.delete();
    models.delete(drop);
    return [];
  }
  const input = new m.VectorString();
  const options = new m.VectorResponseOptions();
  for (const t of texts) {
    input.push_back(t);
    options.push_back({ alignment: false, html: true, qualityScores: false });
  }
  const use = pairs.map((p) => models.get(p));
  const out = use.length > 1 ? service.translateViaPivoting(...use, input, options) : service.translate(...use, input, options);
  const done = texts.map((_, i) => out.get(i).getTranslatedText());
  for (const o of [input, options, out]) o.delete();
  return done;
}
// One after the other, as the engine does one thing at a time.
let line = Promise.resolve();
self.onmessage = ({ data }) => {
  line = line.then(() => work(data)).then(
    (texts) => self.postMessage({ id: data.id, texts }),
    (e) => self.postMessage({ id: data.id, error: String(e) }),
  );
};
