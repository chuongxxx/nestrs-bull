// Run only with pinned BullMQ 5.77.2 and a dedicated disposable loopback Redis.
const assert = require('node:assert/strict');
const { Queue, QueueEvents, Worker } = require('bullmq');
assert.equal(require('bullmq/package.json').version, '5.77.2');
const url = new URL(process.env.NESTRS_BULL_FIXTURE_URL);
assert.equal(url.protocol, 'redis:');
assert.equal(url.hostname, '127.0.0.1');
assert.ok(url.port && !url.username && !url.password);
const connection = { host: '127.0.0.1', port: Number(url.port) };
const prefix = process.env.NESTRS_BULL_WIRE_FIXTURE_PREFIX;
assert.ok(prefix.startsWith('nest-bull-wire-fixture-'));
const events = new QueueEvents('media', {connection, prefix});
const media = new Queue('media', {connection, prefix});
let resolveRustJob;
const rustJob = new Promise(resolve => { resolveRustJob = resolve; });
const node = new Worker('node', async job => {
  assert.equal(job.name, 'cross-language');
  assert.deepEqual(job.data, {source: 'rust', message: 'Tiếng Việt'});
  return {processor: 'node'};
}, {connection, prefix, concurrency: 1});
node.on('completed', () => resolveRustJob());
(async () => {
  try {
    await Promise.all([events.waitUntilReady(), node.waitUntilReady()]);
    const job = await media.add('media-job', {hold: false, source: 'node'});
    await job.waitUntilFinished(events, 14000);
    assert.equal(await job.getState(), 'completed');
    await rustJob;
    console.log('Node BullMQ 5.77.2 confirmed Rust completion in Redis');
  } finally {
    await node.close();
    await events.close();
    await media.close();
  }
})().catch(error => {console.error(error); process.exitCode = 1});
