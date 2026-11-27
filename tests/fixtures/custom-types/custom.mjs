import { CustomType as $CustomType } from "./gleam.mjs";

export class Record extends $CustomType {
  constructor(name, count) {
    super();
    this.name = name;
    this.count = count;
  }
}
export const Record$Record = (name, count) => new Record(name, count);
export const Record$isRecord = (value) => value instanceof Record;
export const Record$Record$name = (value) => value.name;
export const Record$Record$0 = (value) => value.name;
export const Record$Record$count = (value) => value.count;
export const Record$Record$1 = (value) => value.count;

export class Nothing extends $CustomType {}
export const Choice$Nothing$const = new Nothing();
export const Choice$Nothing = () => Choice$Nothing$const;
export const Choice$isNothing = (value) => value instanceof Nothing;

export class One extends $CustomType {
  constructor($0) {
    super();
    this[0] = $0;
  }
}
export const Choice$One = ($0) => new One($0);
export const Choice$isOne = (value) => value instanceof One;
export const Choice$One$0 = (value) => value[0];

export class Mixed extends $CustomType {
  constructor($0, $1, label) {
    super();
    this[0] = $0;
    this[1] = $1;
    this.label = label;
  }
}
export const Choice$Mixed = ($0, $1, label) => new Mixed($0, $1, label);
export const Choice$isMixed = (value) => value instanceof Mixed;
export const Choice$Mixed$0 = (value) => value[0];
export const Choice$Mixed$1 = (value) => value[1];
export const Choice$Mixed$label = (value) => value.label;
export const Choice$Mixed$2 = (value) => value.label;

export class Leaf extends $CustomType {
  constructor($0) {
    super();
    this[0] = $0;
  }
}
export const Tree$Leaf = ($0) => new Leaf($0);
export const Tree$isLeaf = (value) => value instanceof Leaf;
export const Tree$Leaf$0 = (value) => value[0];

export class Branch extends $CustomType {
  constructor($0) {
    super();
    this[0] = $0;
  }
}
export const Tree$Branch = ($0) => new Branch($0);
export const Tree$isBranch = (value) => value instanceof Branch;
export const Tree$Branch$0 = (value) => value[0];

export class EmptyRecord extends $CustomType {}
export const EmptyRecord$EmptyRecord$const = new EmptyRecord();
export const EmptyRecord$EmptyRecord = () => EmptyRecord$EmptyRecord$const;
export const EmptyRecord$isEmptyRecord = (value) =>
  value instanceof EmptyRecord;

export class Wrapper extends $CustomType {
  constructor(value) {
    super();
    this.value = value;
  }
}
export const Wrapper$Wrapper = (value) => new Wrapper(value);
export const Wrapper$isWrapper = (value) => value instanceof Wrapper;
export const Wrapper$Wrapper$value = (value) => value.value;
export const Wrapper$Wrapper$0 = (value) => value.value;

export class RustNames extends $CustomType {
  constructor(self, match, ctx, value) {
    super();
    this.self = self;
    this.match = match;
    this.ctx = ctx;
    this.value = value;
  }
}
export const RustNames$RustNames = (self, match, ctx, value) =>
  new RustNames(self, match, ctx, value);
export const RustNames$isRustNames = (value) => value instanceof RustNames;
export const RustNames$RustNames$self = (value) => value.self;
export const RustNames$RustNames$0 = (value) => value.self;
export const RustNames$RustNames$match = (value) => value.match;
export const RustNames$RustNames$1 = (value) => value.match;
export const RustNames$RustNames$ctx = (value) => value.ctx;
export const RustNames$RustNames$2 = (value) => value.ctx;
export const RustNames$RustNames$value = (value) => value.value;
export const RustNames$RustNames$3 = (value) => value.value;

export class Large extends $CustomType {
  constructor($0, $1, $2, $3, $4, $5, $6, $7, $8, $9) {
    super();
    this[0] = $0;
    this[1] = $1;
    this[2] = $2;
    this[3] = $3;
    this[4] = $4;
    this[5] = $5;
    this[6] = $6;
    this[7] = $7;
    this[8] = $8;
    this[9] = $9;
  }
}
export const Large$Large = ($0, $1, $2, $3, $4, $5, $6, $7, $8, $9) =>
  new Large($0, $1, $2, $3, $4, $5, $6, $7, $8, $9);
export const Large$isLarge = (value) => value instanceof Large;
export const Large$Large$0 = (value) => value[0];
export const Large$Large$1 = (value) => value[1];
export const Large$Large$2 = (value) => value[2];
export const Large$Large$3 = (value) => value[3];
export const Large$Large$4 = (value) => value[4];
export const Large$Large$5 = (value) => value[5];
export const Large$Large$6 = (value) => value[6];
export const Large$Large$7 = (value) => value[7];
export const Large$Large$8 = (value) => value[8];
export const Large$Large$9 = (value) => value[9];

export function zero() {
  return 7;
}

export function identity(value) {
  return value;
}

export function pair(first, second) {
  return [first, second];
}
