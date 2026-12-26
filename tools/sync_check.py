"""Did the computers of a recorded game stay in step? Every computer in a game sends a checksum of its own simulation about
once in 60 frames, and the recording keeps them all: two that differ for one frame are a desync. Nothing is replayed.

Usage: python -I tools/sync_check.py <demo.sdfz or a folder of them> [more ...] [--since YYYY-MM-DD]
Prints one line a game that two or more computers played: frames compared, frames that disagree, which computers (by their
player number) were alone, and the AIs in it. A game on one computer can't disagree and is only counted. Exit 1 when a game
with Anarva in it disagrees.
"""
import collections
import glob
import gzip
import os
import re
import struct
import sys

SYNC = 33  # NETMSG_SYNCRESPONSE: player (1 byte), frame (4), checksum (4)


def checksums(data):
    """The checksums by frame and player number, and the names of the AIs, of an unpacked demo."""
    header = struct.unpack_from('<i', data, 20)[0]
    script = struct.unpack_from('<i', data, 304)[0]
    ais = re.findall(r'shortname\s*=\s*([^;]+)', data[header:header + script].decode('latin1'), re.I)
    frames, i = collections.defaultdict(dict), header + script
    while i + 8 <= len(data):
        n = struct.unpack_from('<I', data, i + 4)[0]
        i += 8
        if n == 0 or i + n > len(data):
            break
        if data[i] == SYNC and n >= 10:
            player, frame, check = struct.unpack_from('<BiI', data, i + 1)
            frames[frame][player] = check
        i += n
    return frames, collections.Counter(a.strip() for a in ais)


def judge(frames):
    """(frames that two or more computers reported, those that disagree, how often each computer was in the minority)."""
    shared = [f for f in sorted(frames) if len(frames[f]) > 1]
    bad = [f for f in shared if len(set(frames[f].values())) > 1]
    odd = collections.Counter()
    for f in bad:
        most = collections.Counter(frames[f].values()).most_common(1)[0][0]
        odd.update(p for p, c in frames[f].items() if c != most)
    return shared, bad, odd


def main(args):
    """Judge every demo named; the exit code."""
    since = ''
    if '--since' in args:
        k = args.index('--since')
        since = args[k + 1]
        args = args[:k] + args[k + 2:]
    demos = [d for a in args for d in (sorted(glob.glob(os.path.join(a, '*.sdfz'))) if os.path.isdir(a) else [a])]
    demos = [d for d in demos if os.path.basename(d)[:10] >= since]
    alone = unread = ours = failed = compared = 0
    for d in demos:
        try:
            frames, ais = checksums(gzip.open(d).read())
        except (OSError, EOFError, struct.error):
            unread += 1
            continue
        shared, bad, odd = judge(frames)
        if not shared:
            alone += 1
            continue
        if ais['Anarva']:
            ours, compared, failed = ours + 1, compared + len(shared), failed + bool(bad)
        if bad or ais['Anarva']:
            what = f'DESYNC from frame {bad[0]}, alone {dict(odd)}' if bad else 'in step'
            print(f'{os.path.basename(d)[:60]}: {len(shared)} compared, {len(bad)} disagree: {what}; AIs {dict(ais)}')
    print(f'{len(demos)} demos: {unread} unread, {alone} on one computer; with Anarva on two or more: {ours} games, '
          f'{compared} comparisons, {failed} games out of step')
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
