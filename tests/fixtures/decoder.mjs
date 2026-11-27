var __defProp = Object.defineProperty;
var __export = (target, all) => {
  for (var name in all)
    __defProp(target, name, { get: all[name], enumerable: true });
};

// domain/build/dev/javascript/prelude.mjs
var prelude_exports = {};
__export(prelude_exports, {
  BitArray: () => BitArray,
  BitArray$BitArray: () => BitArray$BitArray,
  BitArray$BitArray$data: () => BitArray$BitArray$data,
  BitArray$isBitArray: () => BitArray$isBitArray,
  CustomType: () => CustomType,
  Empty: () => Empty,
  Error: () => Error2,
  List: () => List,
  List$Empty: () => List$Empty,
  List$Empty$const: () => List$Empty$const,
  List$NonEmpty: () => List$NonEmpty,
  List$NonEmpty$first: () => List$NonEmpty$first,
  List$NonEmpty$rest: () => List$NonEmpty$rest,
  List$isEmpty: () => List$isEmpty,
  List$isNonEmpty: () => List$isNonEmpty,
  NonEmpty: () => NonEmpty,
  Ok: () => Ok,
  Result: () => Result,
  Result$Error: () => Result$Error,
  Result$Error$0: () => Result$Error$0,
  Result$Ok: () => Result$Ok,
  Result$Ok$0: () => Result$Ok$0,
  Result$isError: () => Result$isError,
  Result$isOk: () => Result$isOk,
  UtfCodepoint: () => UtfCodepoint,
  bitArraySlice: () => bitArraySlice,
  bitArraySliceToFloat: () => bitArraySliceToFloat,
  bitArraySliceToInt: () => bitArraySliceToInt,
  codepointBits: () => codepointBits,
  codepointToUtf16: () => codepointToUtf16,
  codepointToUtf32: () => codepointToUtf32,
  divideFloat: () => divideFloat,
  divideInt: () => divideInt,
  isEqual: () => isEqual,
  makeError: () => makeError,
  prepend: () => prepend,
  remainderInt: () => remainderInt,
  sizedFloat: () => sizedFloat,
  sizedInt: () => sizedInt,
  stringBits: () => stringBits,
  stringToUtf16: () => stringToUtf16,
  stringToUtf32: () => stringToUtf32,
  toBitArray: () => toBitArray,
  toList: () => toList
});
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
    let length2 = 0;
    while (current) {
      current = current.tail;
      length2++;
    }
    return length2 - 1;
  }
};
function prepend(element, tail) {
  return new NonEmpty(element, tail);
}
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
var List$Empty = () => List$Empty$const;
var List$isEmpty = (value) => value instanceof Empty;
var NonEmpty = class extends List {
  constructor(head, tail) {
    super();
    this.head = head;
    this.tail = tail;
  }
};
var List$NonEmpty = (head, tail) => new NonEmpty(head, tail);
var List$isNonEmpty = (value) => value instanceof NonEmpty;
var List$NonEmpty$first = (value) => value.head;
var List$NonEmpty$rest = (value) => value.tail;
var BitArray = class {
  /**
   * The size in bits of this bit array's data.
   *
   * @type {number}
   */
  bitSize;
  /**
   * The size in bytes of this bit array's data. If this bit array doesn't store
   * a whole number of bytes then this value is rounded up.
   *
   * @type {number}
   */
  byteSize;
  /**
   * The number of unused high bits in the first byte of this bit array's
   * buffer prior to the start of its data. The value of any unused high bits is
   * undefined.
   *
   * The bit offset will be in the range 0-7.
   *
   * @type {number}
   */
  bitOffset;
  /**
   * The raw bytes that hold this bit array's data.
   *
   * If `bitOffset` is not zero then there are unused high bits in the first
   * byte of this buffer.
   *
   * If `bitOffset + bitSize` is not a multiple of 8 then there are unused low
   * bits in the last byte of this buffer.
   *
   * @type {Uint8Array}
   */
  rawBuffer;
  /**
   * Constructs a new bit array from a `Uint8Array`, an optional size in
   * bits, and an optional bit offset.
   *
   * If no bit size is specified it is taken as `buffer.length * 8`, i.e. all
   * bytes in the buffer make up the new bit array's data.
   *
   * If no bit offset is specified it defaults to zero, i.e. there are no unused
   * high bits in the first byte of the buffer.
   *
   * @param {Uint8Array} buffer
   * @param {number} [bitSize]
   * @param {number} [bitOffset]
   */
  constructor(buffer, bitSize, bitOffset) {
    if (!(buffer instanceof Uint8Array)) {
      throw globalThis.Error(
        "BitArray can only be constructed from a Uint8Array"
      );
    }
    this.bitSize = bitSize ?? buffer.length * 8;
    this.byteSize = Math.trunc((this.bitSize + 7) / 8);
    this.bitOffset = bitOffset ?? 0;
    if (this.bitSize < 0) {
      throw globalThis.Error(`BitArray bit size is invalid: ${this.bitSize}`);
    }
    if (this.bitOffset < 0 || this.bitOffset > 7) {
      throw globalThis.Error(
        `BitArray bit offset is invalid: ${this.bitOffset}`
      );
    }
    if (buffer.length !== Math.trunc((this.bitOffset + this.bitSize + 7) / 8)) {
      throw globalThis.Error("BitArray buffer length is invalid");
    }
    this.rawBuffer = buffer;
  }
  /**
   * Returns a specific byte in this bit array. If the byte index is out of
   * range then `undefined` is returned.
   *
   * When returning the final byte of a bit array with a bit size that's not a
   * multiple of 8, the content of the unused low bits are undefined.
   *
   * @param {number} index
   * @returns {number | undefined}
   */
  byteAt(index2) {
    if (index2 < 0 || index2 >= this.byteSize) {
      return void 0;
    }
    return bitArrayByteAt(this.rawBuffer, this.bitOffset, index2);
  }
  equals(other) {
    if (this.bitSize !== other.bitSize) {
      return false;
    }
    const wholeByteCount = Math.trunc(this.bitSize / 8);
    if (this.bitOffset === 0 && other.bitOffset === 0) {
      for (let i = 0; i < wholeByteCount; i++) {
        if (this.rawBuffer[i] !== other.rawBuffer[i]) {
          return false;
        }
      }
      const trailingBitsCount = this.bitSize % 8;
      if (trailingBitsCount) {
        const unusedLowBitCount = 8 - trailingBitsCount;
        if (this.rawBuffer[wholeByteCount] >> unusedLowBitCount !== other.rawBuffer[wholeByteCount] >> unusedLowBitCount) {
          return false;
        }
      }
    } else {
      for (let i = 0; i < wholeByteCount; i++) {
        const a = bitArrayByteAt(this.rawBuffer, this.bitOffset, i);
        const b = bitArrayByteAt(other.rawBuffer, other.bitOffset, i);
        if (a !== b) {
          return false;
        }
      }
      const trailingBitsCount = this.bitSize % 8;
      if (trailingBitsCount) {
        const a = bitArrayByteAt(
          this.rawBuffer,
          this.bitOffset,
          wholeByteCount
        );
        const b = bitArrayByteAt(
          other.rawBuffer,
          other.bitOffset,
          wholeByteCount
        );
        const unusedLowBitCount = 8 - trailingBitsCount;
        if (a >> unusedLowBitCount !== b >> unusedLowBitCount) {
          return false;
        }
      }
    }
    return true;
  }
  /**
   * Returns this bit array's internal buffer.
   *
   * @deprecated
   *
   * @returns {Uint8Array}
   */
  get buffer() {
    if (this.bitOffset !== 0 || this.bitSize % 8 !== 0) {
      throw new globalThis.Error(
        "BitArray.buffer does not support unaligned bit arrays"
      );
    }
    return this.rawBuffer;
  }
  /**
   * Returns the length in bytes of this bit array's internal buffer.
   *
   * @deprecated
   *
   * @returns {number}
   */
  get length() {
    if (this.bitOffset !== 0 || this.bitSize % 8 !== 0) {
      throw new globalThis.Error(
        "BitArray.length does not support unaligned bit arrays"
      );
    }
    return this.rawBuffer.length;
  }
};
var BitArray$BitArray = (buffer, bitSize, bitOffset) => new BitArray(buffer, bitSize, bitOffset);
var BitArray$isBitArray = (value) => value instanceof BitArray;
var BitArray$BitArray$data = (bitArray) => {
  if (bitArray.bitSize % 8 !== 0)
    throw new globalThis.Error(
      "BitArray$BitArray$data called on un-aligned bit array"
    );
  const array = bitArray.rawBuffer;
  return new DataView(array.buffer, array.byteOffset, bitArray.byteSize);
};
function bitArrayByteAt(buffer, bitOffset, index2) {
  if (bitOffset === 0) {
    return buffer[index2] ?? 0;
  } else {
    const a = buffer[index2] << bitOffset & 255;
    const b = buffer[index2 + 1] >> 8 - bitOffset;
    return a | b;
  }
}
var UtfCodepoint = class {
  constructor(value) {
    this.value = value;
  }
};
function bitArraySlice(bitArray, start, end) {
  end ??= bitArray.bitSize;
  bitArrayValidateRange(bitArray, start, end);
  if (start === end) {
    return new BitArray(new Uint8Array());
  }
  if (start === 0 && end === bitArray.bitSize) {
    return bitArray;
  }
  start += bitArray.bitOffset;
  end += bitArray.bitOffset;
  const startByteIndex = Math.trunc(start / 8);
  const endByteIndex = Math.trunc((end + 7) / 8);
  const byteLength = endByteIndex - startByteIndex;
  let buffer;
  if (startByteIndex === 0 && byteLength === bitArray.rawBuffer.byteLength) {
    buffer = bitArray.rawBuffer;
  } else {
    buffer = new Uint8Array(
      bitArray.rawBuffer.buffer,
      bitArray.rawBuffer.byteOffset + startByteIndex,
      byteLength
    );
  }
  return new BitArray(buffer, end - start, start % 8);
}
function bitArraySliceToFloat(bitArray, start, end, isBigEndian) {
  bitArrayValidateRange(bitArray, start, end);
  const floatSize = end - start;
  if (floatSize !== 16 && floatSize !== 32 && floatSize !== 64) {
    const msg = `Sized floats must be 16-bit, 32-bit or 64-bit, got size of ${floatSize} bits`;
    throw new globalThis.Error(msg);
  }
  start += bitArray.bitOffset;
  const isStartByteAligned = start % 8 === 0;
  if (isStartByteAligned) {
    const view2 = new DataView(
      bitArray.rawBuffer.buffer,
      bitArray.rawBuffer.byteOffset + start / 8
    );
    if (floatSize === 64) {
      return view2.getFloat64(0, !isBigEndian);
    } else if (floatSize === 32) {
      return view2.getFloat32(0, !isBigEndian);
    } else if (floatSize === 16) {
      return fp16UintToNumber(view2.getUint16(0, !isBigEndian));
    }
  }
  const alignedBytes = new Uint8Array(floatSize / 8);
  const byteOffset = Math.trunc(start / 8);
  for (let i = 0; i < alignedBytes.length; i++) {
    alignedBytes[i] = bitArrayByteAt(
      bitArray.rawBuffer,
      start % 8,
      byteOffset + i
    );
  }
  const view = new DataView(alignedBytes.buffer);
  if (floatSize === 64) {
    return view.getFloat64(0, !isBigEndian);
  } else if (floatSize === 32) {
    return view.getFloat32(0, !isBigEndian);
  } else {
    return fp16UintToNumber(view.getUint16(0, !isBigEndian));
  }
}
function bitArraySliceToInt(bitArray, start, end, isBigEndian, isSigned) {
  bitArrayValidateRange(bitArray, start, end);
  if (start === end) {
    return 0;
  }
  start += bitArray.bitOffset;
  end += bitArray.bitOffset;
  const isStartByteAligned = start % 8 === 0;
  const isEndByteAligned = end % 8 === 0;
  if (isStartByteAligned && isEndByteAligned) {
    return intFromAlignedSlice(
      bitArray,
      start / 8,
      end / 8,
      isBigEndian,
      isSigned
    );
  }
  const size2 = end - start;
  const startByteIndex = Math.trunc(start / 8);
  const endByteIndex = Math.trunc((end - 1) / 8);
  if (startByteIndex == endByteIndex) {
    const mask2 = 255 >> start % 8;
    const unusedLowBitCount = (8 - end % 8) % 8;
    let value = (bitArray.rawBuffer[startByteIndex] & mask2) >> unusedLowBitCount;
    if (isSigned) {
      const highBit = 2 ** (size2 - 1);
      if (value >= highBit) {
        value -= highBit * 2;
      }
    }
    return value;
  }
  if (size2 <= 53) {
    return intFromUnalignedSliceUsingNumber(
      bitArray.rawBuffer,
      start,
      end,
      isBigEndian,
      isSigned
    );
  } else {
    return intFromUnalignedSliceUsingBigInt(
      bitArray.rawBuffer,
      start,
      end,
      isBigEndian,
      isSigned
    );
  }
}
function toBitArray(segments) {
  if (segments.length === 0) {
    return new BitArray(new Uint8Array());
  }
  if (segments.length === 1) {
    const segment = segments[0];
    if (segment instanceof BitArray) {
      return segment;
    }
    if (segment instanceof Uint8Array) {
      return new BitArray(segment);
    }
    return new BitArray(new Uint8Array(
      /** @type {number[]} */
      segments
    ));
  }
  let bitSize = 0;
  let areAllSegmentsNumbers = true;
  for (const segment of segments) {
    if (segment instanceof BitArray) {
      bitSize += segment.bitSize;
      areAllSegmentsNumbers = false;
    } else if (segment instanceof Uint8Array) {
      bitSize += segment.byteLength * 8;
      areAllSegmentsNumbers = false;
    } else {
      bitSize += 8;
    }
  }
  if (areAllSegmentsNumbers) {
    return new BitArray(new Uint8Array(
      /** @type {number[]} */
      segments
    ));
  }
  const buffer = new Uint8Array(Math.trunc((bitSize + 7) / 8));
  let cursor = 0;
  for (let segment of segments) {
    const isCursorByteAligned = cursor % 8 === 0;
    if (segment instanceof BitArray) {
      if (isCursorByteAligned && segment.bitOffset === 0) {
        buffer.set(segment.rawBuffer, cursor / 8);
        cursor += segment.bitSize;
        const trailingBitsCount = segment.bitSize % 8;
        if (trailingBitsCount !== 0) {
          const lastByteIndex = Math.trunc(cursor / 8);
          buffer[lastByteIndex] >>= 8 - trailingBitsCount;
          buffer[lastByteIndex] <<= 8 - trailingBitsCount;
        }
      } else {
        appendUnalignedBits(
          segment.rawBuffer,
          segment.bitSize,
          segment.bitOffset
        );
      }
    } else if (segment instanceof Uint8Array) {
      if (isCursorByteAligned) {
        buffer.set(segment, cursor / 8);
        cursor += segment.byteLength * 8;
      } else {
        appendUnalignedBits(segment, segment.byteLength * 8, 0);
      }
    } else {
      if (isCursorByteAligned) {
        buffer[cursor / 8] = segment;
        cursor += 8;
      } else {
        appendUnalignedBits(new Uint8Array([segment]), 8, 0);
      }
    }
  }
  function appendUnalignedBits(unalignedBits, size2, offset) {
    if (size2 === 0) {
      return;
    }
    const byteSize = Math.trunc(size2 + 7 / 8);
    const highBitsCount = cursor % 8;
    const lowBitsCount = 8 - highBitsCount;
    let byteIndex = Math.trunc(cursor / 8);
    for (let i = 0; i < byteSize; i++) {
      let byte = bitArrayByteAt(unalignedBits, offset, i);
      if (size2 < 8) {
        byte >>= 8 - size2;
        byte <<= 8 - size2;
      }
      buffer[byteIndex] |= byte >> highBitsCount;
      let appendedBitsCount = size2 - Math.max(0, size2 - lowBitsCount);
      size2 -= appendedBitsCount;
      cursor += appendedBitsCount;
      if (size2 === 0) {
        break;
      }
      buffer[++byteIndex] = byte << lowBitsCount;
      appendedBitsCount = size2 - Math.max(0, size2 - highBitsCount);
      size2 -= appendedBitsCount;
      cursor += appendedBitsCount;
    }
  }
  return new BitArray(buffer, bitSize);
}
function sizedFloat(value, size2, isBigEndian) {
  if (size2 !== 16 && size2 !== 32 && size2 !== 64) {
    const msg = `Sized floats must be 16-bit, 32-bit or 64-bit, got size of ${size2} bits`;
    throw new globalThis.Error(msg);
  }
  if (size2 === 16) {
    return numberToFp16Uint(value, isBigEndian);
  }
  const buffer = new Uint8Array(size2 / 8);
  const view = new DataView(buffer.buffer);
  if (size2 == 64) {
    view.setFloat64(0, value, !isBigEndian);
  } else {
    view.setFloat32(0, value, !isBigEndian);
  }
  return buffer;
}
function sizedInt(value, size2, isBigEndian) {
  if (size2 <= 0) {
    return new Uint8Array();
  }
  if (size2 === 8) {
    return new Uint8Array([value]);
  }
  if (size2 < 8) {
    value <<= 8 - size2;
    return new BitArray(new Uint8Array([value]), size2);
  }
  const buffer = new Uint8Array(Math.trunc((size2 + 7) / 8));
  const trailingBitsCount = size2 % 8;
  const unusedBitsCount = 8 - trailingBitsCount;
  if (size2 <= 32) {
    if (isBigEndian) {
      let i = buffer.length - 1;
      if (trailingBitsCount) {
        buffer[i--] = value << unusedBitsCount & 255;
        value >>= trailingBitsCount;
      }
      for (; i >= 0; i--) {
        buffer[i] = value;
        value >>= 8;
      }
    } else {
      let i = 0;
      const wholeByteCount = Math.trunc(size2 / 8);
      for (; i < wholeByteCount; i++) {
        buffer[i] = value;
        value >>= 8;
      }
      if (trailingBitsCount) {
        buffer[i] = value << unusedBitsCount;
      }
    }
  } else {
    const bigTrailingBitsCount = BigInt(trailingBitsCount);
    const bigUnusedBitsCount = BigInt(unusedBitsCount);
    let bigValue = BigInt(value);
    if (isBigEndian) {
      let i = buffer.length - 1;
      if (trailingBitsCount) {
        buffer[i--] = Number(bigValue << bigUnusedBitsCount);
        bigValue >>= bigTrailingBitsCount;
      }
      for (; i >= 0; i--) {
        buffer[i] = Number(bigValue);
        bigValue >>= 8n;
      }
    } else {
      let i = 0;
      const wholeByteCount = Math.trunc(size2 / 8);
      for (; i < wholeByteCount; i++) {
        buffer[i] = Number(bigValue);
        bigValue >>= 8n;
      }
      if (trailingBitsCount) {
        buffer[i] = Number(bigValue << bigUnusedBitsCount);
      }
    }
  }
  if (trailingBitsCount) {
    return new BitArray(buffer, size2);
  }
  return buffer;
}
function intFromAlignedSlice(bitArray, start, end, isBigEndian, isSigned) {
  const byteSize = end - start;
  if (byteSize <= 6) {
    return intFromAlignedSliceUsingNumber(
      bitArray.rawBuffer,
      start,
      end,
      isBigEndian,
      isSigned
    );
  } else {
    return intFromAlignedSliceUsingBigInt(
      bitArray.rawBuffer,
      start,
      end,
      isBigEndian,
      isSigned
    );
  }
}
function intFromAlignedSliceUsingNumber(buffer, start, end, isBigEndian, isSigned) {
  const byteSize = end - start;
  let value = 0;
  if (isBigEndian) {
    for (let i = start; i < end; i++) {
      value *= 256;
      value += buffer[i];
    }
  } else {
    for (let i = end - 1; i >= start; i--) {
      value *= 256;
      value += buffer[i];
    }
  }
  if (isSigned) {
    const highBit = 2 ** (byteSize * 8 - 1);
    if (value >= highBit) {
      value -= highBit * 2;
    }
  }
  return value;
}
function intFromAlignedSliceUsingBigInt(buffer, start, end, isBigEndian, isSigned) {
  const byteSize = end - start;
  let value = 0n;
  if (isBigEndian) {
    for (let i = start; i < end; i++) {
      value *= 256n;
      value += BigInt(buffer[i]);
    }
  } else {
    for (let i = end - 1; i >= start; i--) {
      value *= 256n;
      value += BigInt(buffer[i]);
    }
  }
  if (isSigned) {
    const highBit = 1n << BigInt(byteSize * 8 - 1);
    if (value >= highBit) {
      value -= highBit * 2n;
    }
  }
  return Number(value);
}
function intFromUnalignedSliceUsingNumber(buffer, start, end, isBigEndian, isSigned) {
  const isStartByteAligned = start % 8 === 0;
  let size2 = end - start;
  let byteIndex = Math.trunc(start / 8);
  let value = 0;
  if (isBigEndian) {
    if (!isStartByteAligned) {
      const leadingBitsCount = 8 - start % 8;
      value = buffer[byteIndex++] & (1 << leadingBitsCount) - 1;
      size2 -= leadingBitsCount;
    }
    while (size2 >= 8) {
      value *= 256;
      value += buffer[byteIndex++];
      size2 -= 8;
    }
    if (size2 > 0) {
      value *= 2 ** size2;
      value += buffer[byteIndex] >> 8 - size2;
    }
  } else {
    if (isStartByteAligned) {
      let size3 = end - start;
      let scale = 1;
      while (size3 >= 8) {
        value += buffer[byteIndex++] * scale;
        scale *= 256;
        size3 -= 8;
      }
      value += (buffer[byteIndex] >> 8 - size3) * scale;
    } else {
      const highBitsCount = start % 8;
      const lowBitsCount = 8 - highBitsCount;
      let size3 = end - start;
      let scale = 1;
      while (size3 >= 8) {
        const byte = buffer[byteIndex] << highBitsCount | buffer[byteIndex + 1] >> lowBitsCount;
        value += (byte & 255) * scale;
        scale *= 256;
        size3 -= 8;
        byteIndex++;
      }
      if (size3 > 0) {
        const lowBitsUsed = size3 - Math.max(0, size3 - lowBitsCount);
        let trailingByte = (buffer[byteIndex] & (1 << lowBitsCount) - 1) >> lowBitsCount - lowBitsUsed;
        size3 -= lowBitsUsed;
        if (size3 > 0) {
          trailingByte *= 2 ** size3;
          trailingByte += buffer[byteIndex + 1] >> 8 - size3;
        }
        value += trailingByte * scale;
      }
    }
  }
  if (isSigned) {
    const highBit = 2 ** (end - start - 1);
    if (value >= highBit) {
      value -= highBit * 2;
    }
  }
  return value;
}
function intFromUnalignedSliceUsingBigInt(buffer, start, end, isBigEndian, isSigned) {
  const isStartByteAligned = start % 8 === 0;
  let size2 = end - start;
  let byteIndex = Math.trunc(start / 8);
  let value = 0n;
  if (isBigEndian) {
    if (!isStartByteAligned) {
      const leadingBitsCount = 8 - start % 8;
      value = BigInt(buffer[byteIndex++] & (1 << leadingBitsCount) - 1);
      size2 -= leadingBitsCount;
    }
    while (size2 >= 8) {
      value *= 256n;
      value += BigInt(buffer[byteIndex++]);
      size2 -= 8;
    }
    if (size2 > 0) {
      value <<= BigInt(size2);
      value += BigInt(buffer[byteIndex] >> 8 - size2);
    }
  } else {
    if (isStartByteAligned) {
      let size3 = end - start;
      let shift = 0n;
      while (size3 >= 8) {
        value += BigInt(buffer[byteIndex++]) << shift;
        shift += 8n;
        size3 -= 8;
      }
      value += BigInt(buffer[byteIndex] >> 8 - size3) << shift;
    } else {
      const highBitsCount = start % 8;
      const lowBitsCount = 8 - highBitsCount;
      let size3 = end - start;
      let shift = 0n;
      while (size3 >= 8) {
        const byte = buffer[byteIndex] << highBitsCount | buffer[byteIndex + 1] >> lowBitsCount;
        value += BigInt(byte & 255) << shift;
        shift += 8n;
        size3 -= 8;
        byteIndex++;
      }
      if (size3 > 0) {
        const lowBitsUsed = size3 - Math.max(0, size3 - lowBitsCount);
        let trailingByte = (buffer[byteIndex] & (1 << lowBitsCount) - 1) >> lowBitsCount - lowBitsUsed;
        size3 -= lowBitsUsed;
        if (size3 > 0) {
          trailingByte <<= size3;
          trailingByte += buffer[byteIndex + 1] >> 8 - size3;
        }
        value += BigInt(trailingByte) << shift;
      }
    }
  }
  if (isSigned) {
    const highBit = 2n ** BigInt(end - start - 1);
    if (value >= highBit) {
      value -= highBit * 2n;
    }
  }
  return Number(value);
}
function fp16UintToNumber(intValue) {
  const sign = intValue >= 32768 ? -1 : 1;
  const exponent = (intValue & 31744) >> 10;
  const fraction = intValue & 1023;
  let value;
  if (exponent === 0) {
    value = 6103515625e-14 * (fraction / 1024);
  } else if (exponent === 31) {
    value = fraction === 0 ? Infinity : NaN;
  } else {
    value = Math.pow(2, exponent - 15) * (1 + fraction / 1024);
  }
  return sign * value;
}
function numberToFp16Uint(value, isBigEndian) {
  const buffer = new Uint8Array(2);
  if (isNaN(value)) {
    buffer[1] = 126;
  } else if (value === Infinity) {
    buffer[1] = 124;
  } else if (value === -Infinity) {
    buffer[1] = 252;
  } else if (value === 0) {
    if (isNegativeZero(value)) {
      buffer[1] = 128;
    }
  } else {
    const sign = value < 0 ? 1 : 0;
    value = Math.abs(value);
    let exponent = Math.floor(Math.log2(value));
    let fraction = value / Math.pow(2, exponent) - 1;
    exponent += 15;
    if (exponent <= 0) {
      exponent = 0;
      fraction = value / Math.pow(2, -14);
    } else if (exponent >= 31) {
      exponent = 31;
      fraction = 0;
    }
    fraction = roundTiesToEven(fraction * 1024);
    if (fraction === 1024) {
      fraction = 0;
      exponent += 1;
    }
    buffer[1] = sign << 7 | (exponent & 31) << 2 | fraction >> 8 & 3;
    buffer[0] = fraction & 255;
  }
  if (isBigEndian) {
    const a = buffer[0];
    buffer[0] = buffer[1];
    buffer[1] = a;
  }
  return buffer;
}
function roundTiesToEven(value) {
  const rounded = Math.round(value);
  if (rounded - value === 0.5 && rounded % 2 !== 0) {
    return rounded - 1;
  }
  return rounded;
}
function isNegativeZero(value) {
  return 1 / value === -Infinity;
}
function bitArrayValidateRange(bitArray, start, end) {
  if (start < 0 || start > bitArray.bitSize || end < start || end > bitArray.bitSize) {
    const msg = `Invalid bit array slice: start = ${start}, end = ${end}, bit size = ${bitArray.bitSize}`;
    throw new globalThis.Error(msg);
  }
}
var utf8Encoder;
function stringBits(string2) {
  utf8Encoder ??= new TextEncoder();
  return utf8Encoder.encode(string2);
}
function codepointBits(codepoint2) {
  return stringBits(String.fromCodePoint(codepoint2.value));
}
function stringToUtf16(string2, isBigEndian) {
  const buffer = new ArrayBuffer(string2.length * 2);
  const bufferView = new DataView(buffer);
  for (let i = 0; i < string2.length; i++) {
    bufferView.setUint16(i * 2, string2.charCodeAt(i), !isBigEndian);
  }
  return new Uint8Array(buffer);
}
function codepointToUtf16(codepoint2, isBigEndian) {
  return stringToUtf16(String.fromCodePoint(codepoint2.value), isBigEndian);
}
function stringToUtf32(string2, isBigEndian) {
  const buffer = new ArrayBuffer(string2.length * 4);
  const bufferView = new DataView(buffer);
  let length2 = 0;
  for (let i = 0; i < string2.length; i++) {
    const codepoint2 = string2.codePointAt(i);
    bufferView.setUint32(length2 * 4, codepoint2, !isBigEndian);
    length2++;
    if (codepoint2 > 65535) {
      i++;
    }
  }
  return new Uint8Array(buffer.slice(0, length2 * 4));
}
function codepointToUtf32(codepoint2, isBigEndian) {
  return stringToUtf32(String.fromCodePoint(codepoint2.value), isBigEndian);
}
var Result = class _Result extends CustomType {
  static isResult(data) {
    return data instanceof _Result;
  }
};
var Ok = class extends Result {
  constructor(value) {
    super();
    this[0] = value;
  }
  isOk() {
    return true;
  }
};
var Result$Ok = (value) => new Ok(value);
var Result$isOk = (value) => value instanceof Ok;
var Result$Ok$0 = (value) => value[0];
var Error2 = class extends Result {
  constructor(detail) {
    super();
    this[0] = detail;
  }
  isOk() {
    return false;
  }
};
var Result$Error = (detail) => new Error2(detail);
var Result$isError = (value) => value instanceof Error2;
var Result$Error$0 = (value) => value[0];
function isEqual(x, y) {
  let values2 = [x, y];
  while (values2.length) {
    let a = values2.pop();
    let b = values2.pop();
    if (a === b) continue;
    if (!isObject(a) || !isObject(b)) return false;
    let unequal = !structurallyCompatibleObjects(a, b) || unequalDates(a, b) || unequalBuffers(a, b) || unequalArrays(a, b) || unequalMaps(a, b) || unequalSets(a, b) || unequalRegExps(a, b);
    if (unequal) return false;
    const proto = Object.getPrototypeOf(a);
    if (proto !== null && typeof proto.equals === "function") {
      try {
        if (a.equals(b)) continue;
        else return false;
      } catch {
      }
    }
    let [keys, get2] = getters(a);
    const ka = keys(a);
    const kb = keys(b);
    if (ka.length !== kb.length) return false;
    for (let k of ka) {
      values2.push(get2(a, k), get2(b, k));
    }
  }
  return true;
}
function getters(object) {
  if (object instanceof Map) {
    return [(x) => x.keys(), (x, y) => x.get(y)];
  } else {
    let extra = object instanceof globalThis.Error ? ["message"] : [];
    return [(x) => [...extra, ...Object.keys(x)], (x, y) => x[y]];
  }
}
function unequalDates(a, b) {
  return a instanceof Date && (a > b || a < b);
}
function unequalBuffers(a, b) {
  return !(a instanceof BitArray) && a.buffer instanceof ArrayBuffer && a.BYTES_PER_ELEMENT && !(a.byteLength === b.byteLength && a.every((n, i) => n === b[i]));
}
function unequalArrays(a, b) {
  return Array.isArray(a) && a.length !== b.length;
}
function unequalMaps(a, b) {
  return a instanceof Map && a.size !== b.size;
}
function unequalSets(a, b) {
  return a instanceof Set && (a.size != b.size || [...a].some((e) => !b.has(e)));
}
function unequalRegExps(a, b) {
  return a instanceof RegExp && (a.source !== b.source || a.flags !== b.flags);
}
function isObject(a) {
  return typeof a === "object" && a !== null;
}
function structurallyCompatibleObjects(a, b) {
  if (typeof a !== "object" && typeof b !== "object" && (!a || !b))
    return false;
  let nonstructural = [Promise, WeakSet, WeakMap, Function];
  if (nonstructural.some((c) => a instanceof c)) return false;
  return a.constructor === b.constructor;
}
function remainderInt(a, b) {
  if (b === 0) {
    return 0;
  } else {
    return a % b;
  }
}
function divideInt(a, b) {
  return Math.trunc(divideFloat(a, b));
}
function divideFloat(a, b) {
  if (b === 0) {
    return 0;
  } else {
    return a / b;
  }
}
function makeError(variant, file, module, line, fn, message, extra) {
  let error = new globalThis.Error(message);
  error.gleam_error = variant;
  error.file = file;
  error.module = module;
  error.line = line;
  error.function = fn;
  error.fn = fn;
  for (let k in extra) error[k] = extra[k];
  return error;
}

// domain/build/dev/javascript/gleam_stdlib/gleam/order.mjs
var Lt = class extends CustomType {
};
var Order$Lt$const = new Lt();
var Eq = class extends CustomType {
};
var Order$Eq$const = new Eq();
var Gt = class extends CustomType {
};
var Order$Gt$const = new Gt();

// domain/build/dev/javascript/gleam_stdlib/gleam/option.mjs
var None = class extends CustomType {
};
var Option$None$const = new None();

// domain/build/dev/javascript/gleam_stdlib/dict.mjs
var referenceMap = /* @__PURE__ */ new WeakMap();
var tempDataView = /* @__PURE__ */ new DataView(
  /* @__PURE__ */ new ArrayBuffer(8)
);
var referenceUID = 0;
function hashByReference(o) {
  const known = referenceMap.get(o);
  if (known !== void 0) {
    return known;
  }
  const hash = referenceUID++;
  if (referenceUID === 2147483647) {
    referenceUID = 0;
  }
  referenceMap.set(o, hash);
  return hash;
}
function hashMerge(a, b) {
  return a ^ b + 2654435769 + (a << 6) + (a >> 2) | 0;
}
function hashString(s) {
  let hash = 0;
  const len = s.length;
  for (let i = 0; i < len; i++) {
    hash = Math.imul(31, hash) + s.charCodeAt(i) | 0;
  }
  return hash;
}
function hashNumber(n) {
  tempDataView.setFloat64(0, n);
  const i = tempDataView.getInt32(0);
  const j = tempDataView.getInt32(4);
  return Math.imul(73244475, i >> 16 ^ i) ^ j;
}
function hashBigInt(n) {
  return hashString(n.toString());
}
function hashObject(o) {
  const proto = Object.getPrototypeOf(o);
  if (proto !== null && typeof proto.hashCode === "function") {
    try {
      const code = o.hashCode(o);
      if (typeof code === "number") {
        return code;
      }
    } catch {
    }
  }
  if (o instanceof Promise || o instanceof WeakSet || o instanceof WeakMap) {
    return hashByReference(o);
  }
  if (o instanceof Date) {
    return hashNumber(o.getTime());
  }
  let h = 0;
  if (o instanceof ArrayBuffer) {
    o = new Uint8Array(o);
  }
  if (Array.isArray(o) || o instanceof Uint8Array) {
    for (let i = 0; i < o.length; i++) {
      h = Math.imul(31, h) + getHash(o[i]) | 0;
    }
  } else if (o instanceof Set) {
    o.forEach((v) => {
      h = h + getHash(v) | 0;
    });
  } else if (o instanceof Map) {
    o.forEach((v, k) => {
      h = h + hashMerge(getHash(v), getHash(k)) | 0;
    });
  } else {
    const keys = Object.keys(o);
    for (let i = 0; i < keys.length; i++) {
      const k = keys[i];
      const v = o[k];
      h = h + hashMerge(getHash(v), hashString(k)) | 0;
    }
  }
  return h;
}
function getHash(u) {
  if (u === null) return 1108378658;
  if (u === void 0) return 1108378659;
  if (u === true) return 1108378657;
  if (u === false) return 1108378656;
  switch (typeof u) {
    case "number":
      return hashNumber(u);
    case "string":
      return hashString(u);
    case "bigint":
      return hashBigInt(u);
    case "object":
      return hashObject(u);
    case "symbol":
      return hashByReference(u);
    case "function":
      return hashByReference(u);
    default:
      return 0;
  }
}
var Dict = class {
  constructor(size2, root) {
    this.size = size2;
    this.root = root;
  }
};
var bits = 5;
var mask = (1 << bits) - 1;
var noElementMarker = /* @__PURE__ */ Symbol();
var errorNil = /* @__PURE__ */ Result$Error(void 0);
function get(dict, key) {
  const result = lookup(dict.root, key, getHash(key));
  return result !== noElementMarker ? Result$Ok(result) : errorNil;
}
function lookup(node, key, hash) {
  for (let shift = 0; shift < 32; shift += bits) {
    const data = node.data;
    const bit = hashbit(hash, shift);
    if (node.nodemap & bit) {
      node = data[data.length - 1 - index(node.nodemap, bit)];
    } else if (node.datamap & bit) {
      const dataidx = Math.imul(index(node.datamap, bit), 2);
      return isEqual(key, data[dataidx]) ? data[dataidx + 1] : noElementMarker;
    } else {
      return noElementMarker;
    }
  }
  const overflow = node.data;
  for (let i = 0; i < overflow.length; i += 2) {
    if (isEqual(key, overflow[i])) {
      return overflow[i + 1];
    }
  }
  return noElementMarker;
}
function popcount(n) {
  n -= n >>> 1 & 1431655765;
  n = (n & 858993459) + (n >>> 2 & 858993459);
  return Math.imul(n + (n >>> 4) & 252645135, 16843009) >>> 24;
}
function index(bitmap, bit) {
  return popcount(bitmap & bit - 1);
}
function hashbit(hash, shift) {
  return 1 << (hash >>> shift & mask);
}

// domain/build/dev/javascript/gleam_stdlib/gleam_stdlib.mjs
var unicode_whitespaces = [
  " ",
  // Space
  "	",
  // Horizontal tab
  "\n",
  // Line feed
  "\v",
  // Vertical tab
  "\f",
  // Form feed
  "\r",
  // Carriage return
  "\x85",
  // Next line
  "\u200E",
  // Left-to-right mark
  "\u200F",
  // Right-to-left mark
  "\u2028",
  // Line separator
  "\u2029"
  // Paragraph separator
].join("");
var trim_start_regex = /* @__PURE__ */ new RegExp(
  `^[${unicode_whitespaces}]*`
);
var trim_end_regex = /* @__PURE__ */ new RegExp(`[${unicode_whitespaces}]*$`);
function classify_dynamic(data) {
  if (typeof data === "string") {
    return "String";
  } else if (typeof data === "boolean") {
    return "Bool";
  } else if (isResult(data)) {
    return "Result";
  } else if (isList(data)) {
    return "List";
  } else if (data instanceof BitArray) {
    return "BitArray";
  } else if (data instanceof Dict) {
    return "Dict";
  } else if (Number.isInteger(data)) {
    return "Int";
  } else if (Array.isArray(data)) {
    return `Array`;
  } else if (typeof data === "number") {
    return "Float";
  } else if (data === null) {
    return "Nil";
  } else if (data === void 0) {
    return "Nil";
  } else {
    const type = typeof data;
    return type.charAt(0).toUpperCase() + type.slice(1);
  }
}
var MIN_I32 = -(2 ** 31);
var MAX_I32 = 2 ** 31 - 1;
var U32 = 2 ** 32;
var MAX_SAFE = Number.MAX_SAFE_INTEGER;
var MIN_SAFE = Number.MIN_SAFE_INTEGER;
function float_to_string(float) {
  const string2 = float.toString().replace("+", "");
  if (string2.indexOf(".") >= 0) {
    return string2;
  } else {
    const index2 = string2.indexOf("e");
    if (index2 >= 0) {
      return string2.slice(0, index2) + ".0" + string2.slice(index2);
    } else if (globalThis.Number.isInteger(float)) {
      return string2 + ".0";
    } else {
      return "//js(" + string2 + ")";
    }
  }
}
function key_to_string(key) {
  if (typeof key === "string") return key;
  if (Number.isInteger(key)) return "" + key;
  if (typeof key === "number") return float_to_string(key);
  return "<" + classify_dynamic(key) + ">";
}
function lookup_field(data, key) {
  if (data instanceof Dict) {
    const result = get(data, key);
    return Result$isOk(result) ? Lookup$Found(Result$Ok$0(result)) : Lookup$Missing();
  }
  if (data instanceof WeakMap || data instanceof Map) {
    return data.has(key) ? Lookup$Found(data.get(key)) : Lookup$Missing();
  }
  const key_is_int = Number.isInteger(key);
  if (key_is_int && key >= 0 && key < 8 && isList(data)) {
    for (let i = 0; List$isNonEmpty(data); i++, data = List$NonEmpty$rest(data)) {
      if (i === key) return Lookup$Found(List$NonEmpty$first(data));
    }
    return Lookup$InvalidIndex();
  }
  if (data !== null && typeof data === "object") {
    return key in data ? Lookup$Found(data[key]) : Lookup$Missing();
  }
  return key_is_int ? Lookup$InvalidIndex() : Lookup$InvalidKey();
}
function decode_list(data, decode, prefix_errors2) {
  if (Array.isArray(data)) return decode_array(data, decode, prefix_errors2);
  if (isList(data)) return decode_gleam_list(data, decode, prefix_errors2);
  return [List$Empty(), decode_error("List", data)];
}
function decode_array(data, decode, prefix_errors2) {
  let converted = new Array(data.length);
  for (let index2 = 0; index2 < data.length; ++index2) {
    const [element, errors] = decode(data[index2]);
    if (List$isNonEmpty(errors)) return [List$Empty(), prefix_errors2(String(index2), errors)];
    converted[index2] = element;
  }
  return [arrayToList(converted), List$Empty()];
}
function decode_gleam_list(data, decode, prefix_errors2) {
  let converted = [];
  for (let index2 = 0; List$isNonEmpty(data); ++index2, data = List$NonEmpty$rest(data)) {
    const [element, errors] = decode(List$NonEmpty$first(data));
    if (List$isNonEmpty(errors)) return [List$Empty(), prefix_errors2(String(index2), errors)];
    converted.push(element);
  }
  return [arrayToList(converted), List$Empty()];
}
function is_int(data) {
  return Number.isInteger(data);
}
function is_string(data) {
  return typeof data === "string";
}
function arrayToList(array) {
  let list2 = List$Empty();
  let i = array.length;
  while (i--) {
    list2 = List$NonEmpty(array[i], list2);
  }
  return list2;
}
function isList(data) {
  return List$isEmpty(data) || List$isNonEmpty(data);
}
function isResult(data) {
  return Result$isOk(data) || Result$isError(data);
}

// domain/build/dev/javascript/gleam_stdlib/gleam/list.mjs
var Ascending = class extends CustomType {
};
var Sorting$Ascending$const = new Ascending();
var Descending = class extends CustomType {
};
var Sorting$Descending$const = new Descending();
function reverse_and_prepend(loop$prefix, loop$suffix) {
  while (true) {
    let prefix = loop$prefix;
    let suffix = loop$suffix;
    if (prefix instanceof Empty) {
      return suffix;
    } else {
      let first$1 = prefix.head;
      let rest$1 = prefix.tail;
      loop$prefix = rest$1;
      loop$suffix = prepend(first$1, suffix);
    }
  }
}
function reverse(list2) {
  return reverse_and_prepend(list2, List$Empty$const);
}
function map_loop(loop$list, loop$fun, loop$acc) {
  while (true) {
    let list2 = loop$list;
    let fun = loop$fun;
    let acc = loop$acc;
    if (list2 instanceof Empty) {
      return reverse(acc);
    } else {
      let first$1 = list2.head;
      let rest$1 = list2.tail;
      loop$list = rest$1;
      loop$fun = fun;
      loop$acc = prepend(fun(first$1), acc);
    }
  }
}
function map2(list2, fun) {
  return map_loop(list2, fun, List$Empty$const);
}
function fold_right(list2, initial, fun) {
  if (list2 instanceof Empty) {
    return initial;
  } else {
    let first$1 = list2.head;
    let rest$1 = list2.tail;
    return fun(fold_right(rest$1, initial, fun), first$1);
  }
}

// domain/build/dev/javascript/gleam_stdlib/gleam/string_tree.mjs
var All = class extends CustomType {
};
var Direction$All$const = new All();

// domain/build/dev/javascript/gleam_stdlib/gleam/string.mjs
var Leading = class extends CustomType {
};
var Direction$Leading$const = new Leading();
var Trailing = class extends CustomType {
};
var Direction$Trailing$const = new Trailing();

// domain/build/dev/javascript/gleam_stdlib/gleam/dynamic/decode.mjs
var DecodeError = class extends CustomType {
  constructor(expected, found, path) {
    super();
    this.expected = expected;
    this.found = found;
    this.path = path;
  }
};
var Decoder = class extends CustomType {
  constructor(function$) {
    super();
    this.function = function$;
  }
};
var Found = class extends CustomType {
  constructor(value) {
    super();
    this.value = value;
  }
};
var Lookup$Found = (value) => new Found(value);
var Missing = class extends CustomType {
};
var Lookup$Missing$const = new Missing();
var Lookup$Missing = () => Lookup$Missing$const;
var InvalidIndex = class extends CustomType {
};
var Lookup$InvalidIndex$const = new InvalidIndex();
var Lookup$InvalidIndex = () => Lookup$InvalidIndex$const;
var InvalidKey = class extends CustomType {
};
var Lookup$InvalidKey$const = new InvalidKey();
var Lookup$InvalidKey = () => Lookup$InvalidKey$const;
var string = /* @__PURE__ */ new Decoder(decode_string);
var int = /* @__PURE__ */ new Decoder(decode_int);
function prefix_errors(key, errors) {
  let key$1 = key_to_string(key);
  return map2(
    errors,
    (error) => {
      return new DecodeError(
        error.expected,
        error.found,
        prepend(key$1, error.path)
      );
    }
  );
}
function list(inner) {
  let decode_element = inner.function;
  return new Decoder(
    (data) => {
      return decode_list(data, decode_element, prefix_errors);
    }
  );
}
function decode_error(expected, found) {
  return prepend(
    new DecodeError(expected, classify_dynamic(found), List$Empty$const),
    List$Empty$const
  );
}
function missing_field_error(key) {
  return prepend(
    new DecodeError(
      "Field",
      "Nothing",
      prepend(key_to_string(key), List$Empty$const)
    ),
    List$Empty$const
  );
}
function at(path, inner) {
  let decode_inner = inner.function;
  let step = (inner2, key) => {
    return (data) => {
      let $ = lookup_field(data, key);
      if ($ instanceof Found) {
        let child = $.value;
        let $1 = inner2(child);
        let $2 = $1[1];
        if ($2 instanceof Empty) {
          return $1;
        } else {
          let value = $1[0];
          let errors = $2;
          return [value, prefix_errors(key, errors)];
        }
      } else if ($ instanceof Missing) {
        return [decode_inner(data)[0], missing_field_error(key)];
      } else if ($ instanceof InvalidIndex) {
        return [decode_inner(data)[0], decode_error("Indexable", data)];
      } else {
        return [decode_inner(data)[0], decode_error("Dict", data)];
      }
    };
  };
  return new Decoder(fold_right(path, decode_inner, step));
}
function run(data, decoder) {
  let $ = decoder.function(data);
  let maybe_invalid_data = $[0];
  let errors = $[1];
  if (errors instanceof Empty) {
    return new Ok(maybe_invalid_data);
  } else {
    return new Error2(errors);
  }
}
function success(data) {
  return new Decoder((_) => {
    return [data, List$Empty$const];
  });
}
function decode_string(data) {
  let $ = is_string(data);
  if ($) {
    return [identity2(data), List$Empty$const];
  } else {
    return ["", decode_error("String", data)];
  }
}
function decode_int(data) {
  let $ = is_int(data);
  if ($) {
    return [identity2(data), List$Empty$const];
  } else {
    return [0, decode_error("Int", data)];
  }
}
function identity2(value) {
  return value;
}

// ../../../tmp/gleam-decoder-fixture/entry.mjs
var gleam_stdlib__gleam_dynamic_decode = {
  int,
  string,
  run,
  list,
  at,
  success
};
var decoder_test_api = {
  int_decoder() {
    return int;
  },
  string_decoder() {
    return string;
  },
  captured_decoder(value) {
    return success(value);
  },
  nested_decoder() {
    return at(toList(["payload", "count"]), int);
  },
  fake_decoder() {
    return { function: () => [1, toList([])] };
  },
  broken_decoder() {
    const decoder = success(1);
    decoder.function = 42;
    return decoder;
  },
  same_decoder(decoder) {
    return decoder === int;
  },
  echo(decoder) {
    return decoder;
  },
  run_nested(decoder, value) {
    return run({ payload: { count: value } }, decoder);
  }
};
export {
  decoder_test_api,
  gleam_stdlib__gleam_dynamic_decode,
  prelude_exports as gream__builtins
};
