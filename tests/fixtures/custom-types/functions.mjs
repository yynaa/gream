// ../../../tmp/gleam-custom-fixture/build/dev/javascript/prelude.mjs
var CustomType = class {
  withFields(fields) {
    let properties = Object.keys(this).map(
      (label) => label in fields ? fields[label] : this[label]
    );
    return new this.constructor(...properties);
  }
};
var List = class {
  static fromArray(array, tail) {
    return toList(array, tail);
  }
  [Symbol.iterator]() {
    return new ListIterator(this);
  }
  toArray() {
    return [...this];
  }
  atLeastLength(desired) {
    let current = this;
    while (desired-- > 0 && current) current = current.tail;
    return current !== void 0;
  }
  hasLength(desired) {
    let current = this;
    while (desired-- > 0 && current) current = current.tail;
    return desired === -1 && current instanceof Empty;
  }
  countLength() {
    let current = this;
    let length = 0;
    while (current) {
      current = current.tail;
      length++;
    }
    return length - 1;
  }
};
function toList(elements, tail) {
  let t = tail || List$Empty$const;
  for (let i = elements.length - 1; i >= 0; --i) {
    t = new NonEmpty(elements[i], t);
  }
  return t;
}
var ListIterator = class {
  #current;
  constructor(current) {
    this.#current = current;
  }
  next() {
    if (this.#current instanceof Empty) {
      return { done: true };
    } else {
      let { head, tail } = this.#current;
      this.#current = tail;
      return { value: head, done: false };
    }
  }
};
var Empty = class extends List {
};
var List$Empty$const = new Empty();
var NonEmpty = class extends List {
  constructor(head, tail) {
    super();
    this.head = head;
    this.tail = tail;
  }
};

// ../../../tmp/gleam-custom-fixture/build/dev/javascript/conversion_fixture/custom.mjs
var Nothing = class extends CustomType {
};
var Choice$Nothing$const = new Nothing();
var EmptyRecord = class extends CustomType {
};
var EmptyRecord$EmptyRecord$const = new EmptyRecord();
function zero() {
  return 7;
}
function identity(value) {
  return value;
}
function pair(first, second) {
  return [first, second];
}

// ../../../tmp/gleam-custom-fixture/functions-entry.mjs
var conversion_fixture__custom = { zero, identity, pair };
var gream__builtins = {};
export {
  conversion_fixture__custom,
  gream__builtins
};
