//! The complete rsync option catalog. The UI is generated from this table and
//! `profile::build_args` turns saved choices back into a command line, so every
//! option lives in exactly one place.

use serde::Serialize;

#[derive(Serialize, Clone, Copy)]
#[serde(tag = "type", content = "choices", rename_all = "lowercase")]
pub enum Kind {
    /// On/off switch, emits the flag.
    Flag,
    /// Flag with one value, emitted as `--flag=value`.
    Text,
    Number,
    /// Path picker (file or folder), emitted as `--flag=value`.
    Path,
    /// Repeatable value, one `--flag=value` per entry.
    List,
    /// Pick one of several complete flags (value is the flag itself).
    Radio(&'static [(&'static str, &'static str)]),
}

#[derive(Serialize, Clone, Copy)]
pub struct Opt {
    pub id: &'static str,
    pub flag: &'static str,
    pub kind: Kind,
    pub group: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub placeholder: &'static str,
    /// Dangerous options get a warning colour in the UI.
    pub danger: bool,
}

const fn o(
    id: &'static str,
    flag: &'static str,
    kind: Kind,
    group: &'static str,
    label: &'static str,
    help: &'static str,
) -> Opt {
    Opt { id, flag, kind, group, label, help, placeholder: "", danger: false }
}
const fn d(mut x: Opt) -> Opt {
    x.danger = true;
    x
}
const fn ph(mut x: Opt, p: &'static str) -> Opt {
    x.placeholder = p;
    x
}

use Kind::*;

const COPY: &str = "What to copy";
const META: &str = "Permissions & metadata";
const DEL: &str = "Deleting";
const UPD: &str = "Updating files";
const FILT: &str = "Include & exclude";
const SPEED: &str = "Speed & network";
const SAFE: &str = "Safety & backups";
const LINKS: &str = "Links";
const OUT: &str = "Output & logging";
const ADV: &str = "Advanced";

pub static CATALOG: &[Opt] = &[
    // ---- What to copy
    o("archive", "--archive", Flag, COPY, "Archive mode", "Recursive, keeps links, permissions, times, owner, group and devices (-a). The usual choice for backups."),
    o("recursive", "--recursive", Flag, COPY, "Recurse into folders", "Copy folders and everything inside them (-r)."),
    o("relative", "--relative", Flag, COPY, "Keep full source path", "Recreate the whole source path below the destination (-R)."),
    o("no-implied-dirs", "--no-implied-dirs", Flag, COPY, "No implied dirs", "With keep-full-path, do not copy the parent folders' attributes."),
    o("dirs", "--dirs", Flag, COPY, "Folders without contents", "Copy folder entries only, not what is inside (-d)."),
    o("mkpath", "--mkpath", Flag, COPY, "Create destination path", "Create missing parent folders of the destination."),
    o("prune-empty-dirs", "--prune-empty-dirs", Flag, COPY, "Skip empty folders", "Do not create folders that end up empty (-m)."),
    o("one-file-system", "--one-file-system", Flag, COPY, "Stay on one filesystem", "Do not cross into other mounted drives (-x)."),
    o("sparse", "--sparse", Flag, COPY, "Sparse files", "Turn runs of zeros into holes to save space (-S)."),
    o("files-from", "--files-from", Path, COPY, "Copy only files listed in…", "Read the list of files to copy from a text file."),
    o("from0", "--from0", Flag, COPY, "List uses NUL separators", "Names in the lists are separated by NUL, not newline (-0)."),
    // ---- Permissions & metadata
    o("perms", "--perms", Flag, META, "Permissions", "Keep file permissions (-p)."),
    o("executability", "--executability", Flag, META, "Executable bit", "Keep only the executable bit (-E)."),
    o("owner", "--owner", Flag, META, "Owner", "Keep the owner, needs root (-o)."),
    o("group", "--group", Flag, META, "Group", "Keep the group (-g)."),
    o("times", "--times", Flag, META, "Modification times", "Keep modification times (-t). Makes later syncs much faster."),
    o("atimes", "--atimes", Flag, META, "Access times", "Keep access times (-U)."),
    o("crtimes", "--crtimes", Flag, META, "Creation times", "Keep creation times where supported (-N)."),
    o("omit-dir-times", "--omit-dir-times", Flag, META, "Skip folder times", "Do not touch folder modification times (-O)."),
    o("omit-link-times", "--omit-link-times", Flag, META, "Skip link times", "Do not touch symlink modification times (-J)."),
    o("devices", "--devices", Flag, META, "Device files", "Copy device files, needs root."),
    o("specials", "--specials", Flag, META, "Special files", "Copy pipes and sockets."),
    o("acls", "--acls", Flag, META, "ACLs", "Keep access control lists (-A, implies permissions)."),
    o("xattrs", "--xattrs", Flag, META, "Extended attributes", "Keep xattrs (-X)."),
    o("numeric-ids", "--numeric-ids", Flag, META, "Numeric IDs", "Do not map user/group names, use the numbers as they are."),
    o("super", "--super", Flag, META, "Act as super-user", "Try super-user operations even when not root."),
    o("fake-super", "--fake-super", Flag, META, "Fake super-user", "Store owner and device info in xattrs, for backups without root."),
    ph(o("chmod", "--chmod", Text, META, "Change permissions", "Apply chmod-style changes to the destination, e.g. D755,F644."), "D755,F644"),
    ph(o("chown", "--chown", Text, META, "Change owner", "Force the owner and group on the destination."), "user:group"),
    ph(o("usermap", "--usermap", Text, META, "Map users", "Map source user names to others."), "old:new"),
    ph(o("groupmap", "--groupmap", Text, META, "Map groups", "Map source group names to others."), "old:new"),
    // ---- Links
    o("links", "--links", Flag, LINKS, "Keep symlinks", "Copy symlinks as symlinks (-l)."),
    o("copy-links", "--copy-links", Flag, LINKS, "Follow symlinks", "Copy the file a symlink points to (-L)."),
    o("copy-unsafe-links", "--copy-unsafe-links", Flag, LINKS, "Follow unsafe links", "Follow only symlinks that point outside the copied tree."),
    o("safe-links", "--safe-links", Flag, LINKS, "Skip unsafe links", "Ignore symlinks that point outside the copied tree."),
    o("munge-links", "--munge-links", Flag, LINKS, "Munge links", "Make symlinks harmless so they cannot be followed by accident."),
    o("copy-dirlinks", "--copy-dirlinks", Flag, LINKS, "Follow folder links (source)", "Treat symlinks to folders on the source as real folders (-k)."),
    o("keep-dirlinks", "--keep-dirlinks", Flag, LINKS, "Keep folder links (destination)", "Treat symlinks to folders on the destination as real folders (-K)."),
    o("hard-links", "--hard-links", Flag, LINKS, "Hard links", "Keep hard links between files (-H)."),
    // ---- Deleting
    d(o("delete", "--delete", Flag, DEL, "Delete extra files", "Remove files from the destination that no longer exist in the source. Makes the destination a mirror.")),
    o("delete-when", "", Radio(&[("--delete-before", "Before transfer"), ("--delete-during", "During transfer"), ("--delete-delay", "Find during, delete after"), ("--delete-after", "After transfer")]), DEL, "When to delete", "Choose when extra files are removed (needs “Delete extra files”)."),
    d(o("delete-excluded", "--delete-excluded", Flag, DEL, "Delete excluded too", "Also remove destination files that match your exclude rules.")),
    o("delete-missing-args", "--delete-missing-args", Flag, DEL, "Delete missing sources", "Delete destination files whose named source does not exist."),
    o("ignore-errors", "--ignore-errors", Flag, DEL, "Delete despite errors", "Keep deleting even if reading some files failed."),
    o("force", "--force", Flag, DEL, "Force folder removal", "Delete non-empty folders that are replaced by files."),
    ph(o("max-delete", "--max-delete", Number, DEL, "Max deletions", "Refuse to delete more than this many files, a good safety net."), "1000"),
    d(o("remove-source-files", "--remove-source-files", Flag, DEL, "Move instead of copy", "Delete source files after they are transferred.")),
    // ---- Updating files
    o("update", "--update", Flag, UPD, "Skip newer files", "Do not overwrite files that are newer on the destination (-u)."),
    o("existing", "--existing", Flag, UPD, "Only existing files", "Update only files that already exist on the destination."),
    o("ignore-existing", "--ignore-existing", Flag, UPD, "Skip existing files", "Never overwrite files that exist on the destination."),
    o("checksum", "--checksum", Flag, UPD, "Compare by checksum", "Skip by checksum instead of size and time (-c). Slower, more exact."),
    o("size-only", "--size-only", Flag, UPD, "Compare size only", "Ignore times, skip files with the same size."),
    o("ignore-times", "--ignore-times", Flag, UPD, "Always re-copy", "Do not skip files with matching time and size (-I)."),
    ph(o("modify-window", "--modify-window", Number, UPD, "Time tolerance", "Treat times this many seconds apart as equal. Use 1 or 2 for FAT drives."), "2"),
    o("whole-file", "--whole-file", Flag, UPD, "Whole files", "Copy whole files, no delta algorithm (-W). Faster on fast local disks."),
    o("no-whole-file", "--no-whole-file", Flag, UPD, "Always use delta", "Use the delta algorithm even for local copies."),
    o("inplace", "--inplace", Flag, UPD, "Update in place", "Write straight into the destination file. Saves space, not atomic."),
    o("append", "--append", Flag, UPD, "Append", "Append data to shorter destination files, assume the start matches."),
    o("append-verify", "--append-verify", Flag, UPD, "Append and verify", "Like append but checks the existing data first."),
    o("partial", "--partial", Flag, UPD, "Keep partial files", "Keep half-copied files so an interrupted transfer can resume."),
    ph(o("partial-dir", "--partial-dir", Path, UPD, "Partial folder", "Put partial files in this folder."), ".rsync-partial"),
    o("delay-updates", "--delay-updates", Flag, UPD, "Delay updates", "Put all updated files in place at the very end."),
    o("fuzzy", "--fuzzy", Flag, UPD, "Fuzzy match", "Look for a similar file to speed up the delta (-y)."),
    ph(o("temp-dir", "--temp-dir", Path, UPD, "Temp folder", "Create temporary files in this folder (-T)."), ""),
    o("preallocate", "--preallocate", Flag, UPD, "Preallocate", "Reserve the file's space before writing."),
    o("fsync", "--fsync", Flag, UPD, "Fsync", "Flush each file to disk after writing."),
    ph(o("block-size", "--block-size", Number, UPD, "Block size", "Force the delta block size in bytes (-B)."), "16384"),
    // ---- Include & exclude
    o("exclude", "--exclude", List, FILT, "Exclude patterns", "Skip anything matching these patterns, e.g. *.tmp or node_modules/"),
    o("include", "--include", List, FILT, "Include patterns", "Re-include matches that an exclude would skip."),
    o("filter", "--filter", List, FILT, "Filter rules", "Advanced filter rules, e.g. “- *.o” or “:- .gitignore”."),
    o("exclude-from", "--exclude-from", Path, FILT, "Exclude list file", "Read exclude patterns from a file."),
    o("include-from", "--include-from", Path, FILT, "Include list file", "Read include patterns from a file."),
    o("cvs-exclude", "--cvs-exclude", Flag, FILT, "Skip VCS junk", "Skip the files CVS ignores: .git, .svn, *.o, *~ (-C)."),
    ph(o("max-size", "--max-size", Text, FILT, "Largest file", "Do not copy files larger than this."), "2G"),
    ph(o("min-size", "--min-size", Text, FILT, "Smallest file", "Do not copy files smaller than this."), "1K"),
    o("ignore-missing-args", "--ignore-missing-args", Flag, FILT, "Ignore missing sources", "Do not fail if a named source file does not exist."),
    // ---- Speed & network
    o("compress", "--compress", Flag, SPEED, "Compress in transit", "Compress data while sending (-z). Helps on slow links, hurts on fast ones."),
    ph(o("compress-level", "--compress-level", Number, SPEED, "Compression level", "0 (none) to 9 (best)."), "3"),
    ph(o("compress-choice", "--compress-choice", Text, SPEED, "Compression method", "zstd, lz4, zlibx, zlib or none."), "zstd"),
    ph(o("bwlimit", "--bwlimit", Text, SPEED, "Speed limit", "Cap the transfer speed. Plain numbers are KiB/s; 10M works."), "10M"),
    ph(o("timeout", "--timeout", Number, SPEED, "I/O timeout", "Give up after this many seconds without data."), "60"),
    ph(o("contimeout", "--contimeout", Number, SPEED, "Connect timeout", "Seconds to wait when connecting to an rsync daemon."), "15"),
    ph(o("stop-after", "--stop-after", Number, SPEED, "Stop after (minutes)", "End the run after this many minutes."), "120"),
    ph(o("stop-at", "--stop-at", Text, SPEED, "Stop at", "End the run at this date and time."), "2026-12-31T06:00"),
    ph(o("rsh", "--rsh", Text, SPEED, "Remote shell command", "Replaces the built-in SSH setup (-e). Leave empty to use the SSH panel."), "ssh -p 2222"),
    ph(o("rsync-path", "--rsync-path", Text, SPEED, "Remote rsync path", "Program to run on the other side."), "sudo rsync"),
    ph(o("port", "--port", Number, SPEED, "Daemon port", "Port for rsync:// daemon connections."), "873"),
    ph(o("address", "--address", Text, SPEED, "Bind address", "Use this local address for outgoing connections."), ""),
    o("ipv4", "--ipv4", Flag, SPEED, "IPv4 only", "Prefer IPv4 (-4)."),
    o("ipv6", "--ipv6", Flag, SPEED, "IPv6 only", "Prefer IPv6 (-6)."),
    // ---- Safety & backups
    o("backup", "--backup", Flag, SAFE, "Keep replaced files", "Rename files before they are overwritten or deleted (-b)."),
    ph(o("backup-dir", "--backup-dir", Path, SAFE, "Backup folder", "Move replaced files here instead of renaming in place."), ""),
    ph(o("suffix", "--suffix", Text, SAFE, "Backup suffix", "Suffix for kept files, default ~ ."), "~"),
    o("link-dest", "--link-dest", List, SAFE, "Hard-link against…", "Link unchanged files to an older backup folder. Gives space-saving snapshots."),
    o("copy-dest", "--copy-dest", List, SAFE, "Copy from…", "Like link-dest but copies unchanged files locally."),
    o("compare-dest", "--compare-dest", List, SAFE, "Compare with…", "Skip files already identical in these folders."),
    o("protect-args", "--protect-args", Flag, SAFE, "Protect special characters", "Stop the remote shell from re-reading spaces and wildcards (-s)."),
    o("trust-sender", "--trust-sender", Flag, SAFE, "Trust sender", "Trust the file list sent by the remote side."),
    // ---- Output & logging
    o("verbose", "--verbose", Flag, OUT, "Verbose", "Extra detail in the log (-v)."),
    o("itemize-changes", "--itemize-changes", Flag, OUT, "Itemize changes", "Show what changes for each file (-i). Great for previews."),
    o("stats", "--stats", Flag, OUT, "Final statistics", "Print a summary of the transfer."),
    o("human-readable", "--human-readable", Flag, OUT, "Human-readable sizes", "Show sizes as K, M, G in the log (-h)."),
    o("quiet", "--quiet", Flag, OUT, "Quiet", "Hide non-error messages (-q)."),
    ph(o("log-file", "--log-file", Path, OUT, "Log file", "Write a log of the run to this file."), ""),
    ph(o("out-format", "--out-format", Text, OUT, "Output format", "Custom per-file output format."), "%i %n%L"),
    ph(o("info", "--info", Text, OUT, "Info flags", "Fine-grained information levels."), "stats2,name1"),
    ph(o("debug", "--debug", Text, OUT, "Debug flags", "Fine-grained debug levels."), "all1"),
    o("8-bit-output", "--8-bit-output", Flag, OUT, "Raw 8-bit output", "Leave high-bit characters unescaped (-8)."),
    o("list-only", "--list-only", Flag, OUT, "List only", "Only list the files that would be copied."),
    // ---- Advanced
    ph(o("iconv", "--iconv", Text, ADV, "Convert file names", "Convert file name character sets."), "UTF-8,ISO-8859-1"),
    o("open-noatime", "--open-noatime", Flag, ADV, "Do not touch access time", "Open source files without updating their access time."),
    o("write-devices", "--write-devices", Flag, ADV, "Write to devices", "Write file data into device files."),
    o("old-args", "--old-args", Flag, ADV, "Old argument handling", "Use the pre-3.0 way of passing paths to the remote."),
    ph(o("checksum-choice", "--checksum-choice", Text, ADV, "Checksum method", "xxh128, xxh3, xxh64, md5, md4 or none."), "xxh3"),
    ph(o("checksum-seed", "--checksum-seed", Number, ADV, "Checksum seed", "Set the block and file checksum seed."), ""),
    ph(o("max-alloc", "--max-alloc", Text, ADV, "Max memory", "Limit a single memory allocation."), "1G"),
    o("no-motd", "--no-motd", Flag, ADV, "No daemon message", "Suppress the daemon's welcome message."),
    o("blocking-io", "--blocking-io", Flag, ADV, "Blocking I/O", "Use blocking I/O for the remote shell."),
];
