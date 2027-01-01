// SPDX-License-Identifier: CC0-1.0
// doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// https://github.com/doldecomp/ogws/tree/e56d61f9d2ba2396af004d260735d7b736f21399
// Only the marked excerpts are upstream. The two by-value bridges below
// use host memory only. The dispatcher owns all guest pointers and IOS calls.
#include <stddef.h>
#include <stdint.h>

typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;

// include/revolution/NAND/nand.h, lines 52-57 and 65-79
typedef enum {
    NAND_ACCESS_NONE,
    NAND_ACCESS_READ,
    NAND_ACCESS_WRITE,
    NAND_ACCESS_RW
} NANDAccessType;

typedef enum {
    // Read/write by owner
    NAND_PERM_RUSR = (NAND_ACCESS_READ << 4),
    NAND_PERM_WUSR = (NAND_ACCESS_WRITE << 4),
    // Read/write by group
    NAND_PERM_RGRP = (NAND_ACCESS_READ << 2),
    NAND_PERM_WGRP = (NAND_ACCESS_WRITE << 2),
    // Read/write by other
    NAND_PERM_ROTH = (NAND_ACCESS_READ << 0),
    NAND_PERM_WOTH = (NAND_ACCESS_WRITE << 0),
    // Read/write by all
    NAND_PERM_RALL = NAND_PERM_RUSR | NAND_PERM_RGRP | NAND_PERM_ROTH,
    NAND_PERM_WALL = NAND_PERM_WUSR | NAND_PERM_WGRP | NAND_PERM_WOTH,
    NAND_PERM_RWALL = NAND_PERM_RALL | NAND_PERM_WALL
} NANDPermission;

// src/revolution/NAND/nand.c, lines 387-416
static void nandSplitPerm(u8 perm, u32* ownerPerm, u32* groupPerm,
                          u32* otherPerm) {
    *ownerPerm = 0;
    *groupPerm = 0;
    *otherPerm = 0;

    if (perm & NAND_PERM_RUSR) {
        *ownerPerm |= NAND_ACCESS_READ;
    }

    if (perm & NAND_PERM_WUSR) {
        *ownerPerm |= NAND_ACCESS_WRITE;
    }

    if (perm & NAND_PERM_RGRP) {
        *groupPerm |= NAND_ACCESS_READ;
    }

    if (perm & NAND_PERM_WGRP) {
        *groupPerm |= NAND_ACCESS_WRITE;
    }

    if (perm & NAND_PERM_ROTH) {
        *otherPerm |= NAND_ACCESS_READ;
    }

    if (perm & NAND_PERM_WOTH) {
        *otherPerm |= NAND_ACCESS_WRITE;
    }
}

typedef struct {
    u32 owner, group, other;
} Permissions;

Permissions ogws_split_perm(u8 perm) {
    Permissions result;
    nandSplitPerm(perm, &result.owner, &result.group, &result.other);
    return result;
}

// include/revolution/FS/fs.h
#define FS_MAX_PATH 64

// src/revolution/FS/fs.c, lines 36-47 and 55-65
typedef enum {
    FS_IOCTL_CREATE_DIR = 3,
    FS_IOCTL_READ_DIR = 4,
    FS_IOCTL_GET_ATTR = 6,
    FS_IOCTL_DELETE_PATH = 7,
    FS_IOCTL_RENAME_PATH = 8,
    FS_IOCTL_CREATE_FILE = 9,
    FS_IOCTL_GET_FILE_STATS = 11,
    FS_IOCTL_SHUTDOWN_FS = 13,

    FS_IOCTLV_GET_USAGE = 12
} FSIoctl;

// For ISFS_Create*/ISFS_GetAttr
typedef struct FSFileIoctl {
    u32 ownerId;            // at 0x0
    u16 groupId;            // at 0x4
    char path[FS_MAX_PATH]; // at 0x6
    u8 ownerPerm;           // at 0x46
    u8 groupPerm;           // at 0x47
    u8 otherPerm;           // at 0x48
    u8 attr;                // at 0x49
    char UNK_0x4A[0x4C - 0x4A];
} FSFileIoctl;

// Return just the fields written after the path copy. Preserve the guest's
// existing owner ID, group ID, path and padding, even on a resumed call.
typedef struct {
    u32 command, size, offset;
    u8 owner, group, other, attr;
} CreateFields;

CreateFields ogws_create_fields(u32 file, u32 attr, u32 ownerPerm,
                                u32 groupPerm, u32 otherPerm) {
    struct { FSFileIoctl fileIoctl; } request, *block = &request;
    CreateFields result;

    // src/revolution/FS/fs.c, ISFS_CreateDir and ISFS_CreateFile,
    // lines 271-274 and 786-789
    block->fileIoctl.attr = attr;
    block->fileIoctl.ownerPerm = ownerPerm;
    block->fileIoctl.groupPerm = groupPerm;
    block->fileIoctl.otherPerm = otherPerm;

    result.command = file ? FS_IOCTL_CREATE_FILE : FS_IOCTL_CREATE_DIR;
    result.size = sizeof(FSFileIoctl);
    result.offset = offsetof(FSFileIoctl, ownerPerm);
    result.owner = block->fileIoctl.ownerPerm;
    result.group = block->fileIoctl.groupPerm;
    result.other = block->fileIoctl.otherPerm;
    result.attr = block->fileIoctl.attr;
    return result;
}
