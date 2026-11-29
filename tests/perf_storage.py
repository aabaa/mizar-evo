#!/usr/bin/env python3
"""PERF-A07 trusted-fixture codec/query microbenchmarks; no publication authority."""
import argparse
import json
import mmap
from pathlib import Path
import struct
import sys
import time
import zlib

FORMATS = ('json', 'compressed_json', 'binary', 'dag', 'indexed', 'mapped', 'selective')
MISSING = object()


def json_bytes(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(',', ':'), allow_nan=False).encode()


def uint(value):
    result = bytearray()
    while value >= 128:
        result.append((value & 127) | 128)
        value >>= 7
    result.append(value)
    return result


def encode(value):
    """Ordinary tagged tree: no sharing or interning, varint lengths/integers."""
    if value is None:
        return b'n'
    if type(value) is bool:
        return b't' if value else b'f'
    if type(value) is int:
        return b'i' + uint(value * 2 if value >= 0 else -value * 2 - 1)
    if type(value) is float:
        return b'd' + struct.pack('<d', value)
    if type(value) is str:
        raw = value.encode()
        return b's' + uint(len(raw)) + raw
    if type(value) is list:
        return b'l' + uint(len(value)) + b''.join(map(encode, value))
    assert type(value) is dict
    return b'o' + uint(len(value)) + b''.join(
        encode(key) + encode(value[key]) for key in sorted(value))


def decode(raw):
    position = 0

    def number():
        nonlocal position
        value, shift = 0, 0
        while True:
            byte = raw[position]
            position += 1
            value |= (byte & 127) << shift
            if byte < 128:
                return value
            shift += 7

    def read():
        nonlocal position
        tag = raw[position]
        position += 1
        if tag == ord('n'):
            return None
        if tag in (ord('t'), ord('f')):
            return tag == ord('t')
        if tag == ord('i'):
            value = number()
            return value // 2 if value % 2 == 0 else -(value // 2) - 1
        if tag == ord('d'):
            value = struct.unpack_from('<d', raw, position)[0]
            position += 8
            return value
        if tag == ord('s'):
            length = number()
            value = bytes(raw[position:position + length]).decode()
            position += length
            return value
        length = number()
        if tag == ord('l'):
            return [read() for _ in range(length)]
        assert tag == ord('o')
        return {read(): read() for _ in range(length)}

    value = read()
    assert position == len(raw)
    return value


def dag_encode(value):
    nodes, interned = [], {}

    def visit(item):
        if type(item) is dict:
            node = ['o', [[visit(key), visit(item[key])] for key in sorted(item)]]
        elif type(item) is list:
            node = ['l', list(map(visit, item))]
        else:
            node = ['v', item]
        signature = encode(node)
        if signature not in interned:
            interned[signature] = len(nodes)
            nodes.append(node)
        return interned[signature]

    root = visit(value)
    return encode([root, nodes])


def dag_decode(raw):
    root, nodes = decode(raw)
    values = []
    for tag, payload in nodes:
        if tag == 'o':
            values.append({values[key]: values[value] for key, value in payload})
        elif tag == 'l':
            values.append([values[index] for index in payload])
        else:
            assert tag == 'v'
            values.append(payload)
    return values[root]


def fixture(descriptor):
    records, seen, genuine_bytes = {}, set(), 0
    metadata = json.loads(descriptor.read_bytes())
    # Driver exports production-decoded records after its validating readback.
    # These opt-in projections are a trusted synthetic oracle, never publication authority.
    exported = metadata.get('trusted_records')
    for ordinal, publication in enumerate(metadata['publications']):
        root = (descriptor.parent / publication['root']).resolve()
        for path in sorted(root.rglob('*')):
            if not path.is_file() or path.resolve() in seen:
                continue
            seen.add(path.resolve())
            raw = path.read_bytes()
            key = f'{ordinal}/{path.relative_to(root).as_posix()}'
            records[key] = exported[key] if exported is not None else json.loads(raw)
            genuine_bytes += len(raw)
    assert records
    assert exported is None or records.keys() == exported.keys(), 'fixture projection mismatch'
    return records, genuine_bytes


def write_variant(directory, format_name, records):
    if format_name in ('indexed', 'mapped', 'selective'):
        index = {}
        with (directory / 'data.bin').open('wb') as output:
            for key, value in records.items():
                cold = format_name == 'selective' and 'proof-witnesses' in key.split('/')
                raw = encode(value)
                if cold:
                    raw = zlib.compress(raw)
                index[key] = [output.tell(), len(raw), cold]
                output.write(raw)
        (directory / 'index.json').write_bytes(json_bytes(index))
    else:
        if format_name == 'binary':
            raw = encode(records)
        elif format_name == 'dag':
            raw = dag_encode(records)
        else:
            raw = json_bytes(records)
            if format_name == 'compressed_json':
                raw = zlib.compress(raw)
        (directory / 'data.bin').write_bytes(raw)


def load_variant(directory, format_name):
    """Return exact file-record lookup, keys, cleanup; no semantic queries."""
    if format_name in ('indexed', 'mapped', 'selective'):
        index = json.loads((directory / 'index.json').read_bytes())
        if format_name == 'indexed':
            data = (directory / 'data.bin').read_bytes()
            close = lambda: None
        else:
            with (directory / 'data.bin').open('rb') as stream:
                data = mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ)
            close = data.close

        def lookup(key):
            entry = index.get(key)
            if entry is None:
                return MISSING
            offset, length, compressed = entry
            raw = data[offset:offset + length]
            return decode(zlib.decompress(raw) if compressed else raw)

        return lookup, set(index), close
    raw = (directory / 'data.bin').read_bytes()
    if format_name == 'binary':
        records = decode(raw)
    elif format_name == 'dag':
        records = dag_decode(raw)
    else:
        records = json.loads(zlib.decompress(raw) if format_name == 'compressed_json' else raw)
    return lambda key: records.get(key, MISSING), set(records), lambda: None


def validate(lookup, keys, oracle):
    assert keys == set(oracle)
    for key, expected in oracle.items():
        # Canonical encodings distinguish bool/int and int/float unlike Python ==.
        assert encode(lookup(key)) == encode(expected), key
        assert lookup(key + '\0missing') is MISSING


def distribution(samples):
    ordered = sorted(samples)
    return dict(count=len(samples), p50_ns=ordered[(len(ordered) - 1) // 2],
                p95_ns=ordered[(95 * len(ordered) + 99) // 100 - 1], max_ns=max(samples),
                queries_per_second=len(samples) * 1e9 / max(sum(samples), 1))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=('build', 'load'))
    parser.add_argument('descriptor', type=Path)
    parser.add_argument('format', choices=FORMATS)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    oracle, genuine_bytes = fixture(args.descriptor.resolve())
    result = dict(operation=args.operation, format=args.format, record_count=len(oracle),
                  genuine_bytes=genuine_bytes, python_version=sys.version,
                  zlib_build_version=zlib.ZLIB_VERSION, zlib_runtime_version=zlib.ZLIB_RUNTIME_VERSION,
                  scope='synthetic codec and exact file-record queries',
                  encoding_method={
                      'json': 'compact sorted UTF-8 JSON record dictionary',
                      'compressed_json': 'zlib default compression of compact JSON record dictionary',
                      'binary': 'ordinary tagged JSON tree with varint lengths and signed integers',
                      'dag': 'exact node/string hash-consing; compact binary node-ID table embedded in data.bin',
                      'indexed': 'binary file-record bodies; persisted JSON offset/length index',
                      'mapped': 'indexed binary bodies accessed through mmap',
                      'selective': 'mmap binary bodies; only proof-witnesses records zlib compressed'
                  }[args.format],
                  byte_method='logical file lengths; excludes directory metadata and allocated blocks',
                  genuine_byte_method='unique physical publication files, excluding descriptor/export and sources',
                  cold_record_count=sum('proof-witnesses' in key.split('/') for key in oracle)
                  if args.format == 'selective' else 0,
                  authority='no proof, import-route, schema, or production codec authority',
                  resource_scope='process peaks include oracle setup and all validation/phases',
                  limitations=['first-process load is not OS-cache cold; build recently wrote files',
                               'no native alternative import, incremental update, or proof outcome',
                               'trusted fixture only; no portability or hostile-input claims'])
    if args.operation == 'build':
        args.output.mkdir(parents=True, exist_ok=False)
        start = time.perf_counter_ns()
        write_variant(args.output, args.format, oracle)
        result['build_ns'] = time.perf_counter_ns() - start
        lookup, keys, close = load_variant(args.output, args.format)
        validate(lookup, keys, oracle)
        close()
        changed = dict(oracle)
        key = next(iter(changed))
        changed[key] = dict(perf_a07_synthetic_replacement=oracle[key], changed=True)
        start = time.perf_counter_ns()
        write_variant(args.output, args.format, changed)
        result['update_rebuild_ns'] = time.perf_counter_ns() - start
        lookup, keys, close = load_variant(args.output, args.format)
        validate(lookup, keys, changed)
        close()
        write_variant(args.output, args.format, oracle)
        files = {path.name: path.stat().st_size for path in args.output.iterdir()}
        result.update(total_bytes=sum(files.values()), persisted_files=files,
                      sidecar_bytes=sum(size for name, size in files.items() if name != 'data.bin'),
                      update_method='replace first record with synthetic wrapper; rebuild all files; restore baseline',
                      build_method='encode and write all data/index files; no fsync; validation excluded')
    else:
        loads, queries = [], []
        for _ in range(3):
            start = time.perf_counter_ns()
            lookup, keys, close = load_variant(args.output, args.format)
            loads.append(time.perf_counter_ns() - start)
            validate(lookup, keys, oracle)
            hits, misses = [], []
            for _ in range(100):
                for key, expected in oracle.items():
                    for query, expected_value, samples in ((key, expected, hits),
                                                           (key + '\0missing', MISSING, misses)):
                        start = time.perf_counter_ns()
                        value = lookup(query)
                        samples.append(time.perf_counter_ns() - start)
                        if expected_value is MISSING:
                            assert value is MISSING
                        else:
                            assert encode(value) == encode(expected_value)
            queries.append(dict(hit=distribution(hits), miss=distribution(misses),
                                all=distribution(hits + misses)))
            close()
        result.update(first_process_load_ns=loads[0], warmed_load_ns=loads[1:],
                      query_runs=queries,
                      query_method='100 repetitions of every exact file-key hit/miss per load; oracle comparison outside timing',
                      load_method=('read index + map data; selected record decode/decompression in query' if
                                   args.format in ('mapped', 'selective') else
                                   'read index + resident encoded bytes; selected record decode in query' if
                                   args.format == 'indexed' else 'read and fully decode resident dictionary; dictionary lookup query'))
    print(json.dumps(result, sort_keys=True))


if __name__ == '__main__':
    main()
