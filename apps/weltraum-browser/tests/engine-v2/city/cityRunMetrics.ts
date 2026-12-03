import assert from "node:assert/strict";

/** One core step of a city run, as read from the normal simulation worker report. */
export interface CityRunStep {
  step:number; totalMs:number; physicsMs:number; stateHash?:string; initialCells:number; terrainCells:number; bodyCells:number;
  particleCells:number; directRemovedCellsTotal:number; implicitLostCellsTotal:number; looseCells?:number;
  unspawnedCells:number; activeBodies:number; bodyCount:number;
}

export type GpuFrame = {frame:number; step:number; frameMs:number|null};

function timings(values:number[]) {
  const sorted = [...values].sort((a,b)=>a-b);
  const rank = (fraction:number) => sorted[Math.ceil(sorted.length * fraction) - 1];
  return {p50:rank(.5), p95:rank(.95), p99:rank(.99), max:sorted[sorted.length - 1]};
}

export function summarizeCityRun(rows:CityRunStep[], frames:GpuFrame[], expectedSteps:number, initialCells:number) {
  assert.equal(rows.length,expectedSteps);
  assert.ok(expectedSteps >= 60);
  let rollingMs = 0, worstMs = -1, worstEndStep = 0;
  let lastAwakeStep = 0, overBudget = 0;
  for (const [index,row] of rows.entries()) {
    assert.equal(row.step,index+1,"missing or repeated core step");
    assert.equal(row.initialCells,initialCells);
    const stocks = [row.terrainCells,row.looseCells ?? 0,row.bodyCells,row.particleCells,row.directRemovedCellsTotal,
      row.implicitLostCellsTotal,row.unspawnedCells];
    assert.ok(stocks.every(value=>Number.isSafeInteger(value) && value>=0),"invalid cell count");
    assert.equal(stocks.reduce((sum,value)=>sum+value,0),initialCells,"cell balance at step " + row.step);
    assert.ok(Number.isInteger(row.activeBodies) && row.activeBodies>=0 &&
      Number.isInteger(row.bodyCount) && row.bodyCount>=row.activeBodies);
    for (const ms of [row.totalMs,row.physicsMs]) assert.ok(Number.isFinite(ms) && ms>=0);
    if (row.activeBodies) lastAwakeStep = row.step;
    if (row.totalMs>16.7) overBudget++;
    rollingMs += row.totalMs;
    if (index>=60) rollingMs -= rows[index-60].totalMs;
    if (index>=59 && rollingMs>worstMs) { worstMs=rollingMs; worstEndStep=row.step; }
  }
  const gpu:number[] = [];
  let previousFrame = 0;
  for (const {frame,step,frameMs} of frames) {
    assert.ok(Number.isInteger(frame) && frame>previousFrame);
    assert.ok(Number.isInteger(step) && step>=1 && step<=expectedSteps);
    previousFrame = frame;
    if (frameMs === null) continue;
    assert.ok(Number.isFinite(frameMs) && frameMs>=0);
    gpu.push(frameMs);
  }
  const stateHash = rows[rows.length-1].stateHash;
  assert.match(stateHash ?? "0000000000000000",/^[0-9a-f]{16}$/);
  return {steps:rows.length, stateHash, coreMs:timings(rows.map(row=>row.totalMs)),
    physicsMs:timings(rows.map(row=>row.physicsMs)), stepsOver16_7Ms:overBudget,
    worstSimulatedSecond:{firstStep:worstEndStep-59,lastStep:worstEndStep,totalCoreMs:worstMs},
    continuouslyAsleepFrom:lastAwakeStep===expectedSteps ? null : lastAwakeStep+1,
    gpuFrames:frames.length, missingGpuFrames:frames.length-gpu.length, gpuMs:gpu.length ? timings(gpu) : null};
}
