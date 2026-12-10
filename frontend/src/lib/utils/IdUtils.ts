export function fromNumber(value: number | string): bigint {
  return Number(value) as unknown as bigint;
}
