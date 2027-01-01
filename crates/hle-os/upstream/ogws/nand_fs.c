// SPDX-License-Identifier: CC0-1.0
// doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// https://github.com/doldecomp/ogws/tree/e56d61f9d2ba2396af004d260735d7b736f21399
// Only the marked excerpts are upstream. The by-value bridges below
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

// src/revolution/NAND/nand.c, lines 356-385
static void nandComposePerm(u8* out, u32 ownerPerm, u32 groupPerm,
                            u32 otherPerm) {
    u32 perm = 0;

    if (ownerPerm & NAND_ACCESS_READ) {
        perm |= NAND_PERM_RUSR;
    }

    if (ownerPerm & NAND_ACCESS_WRITE) {
        perm |= NAND_PERM_WUSR;
    }

    if (groupPerm & NAND_ACCESS_READ) {
        perm |= NAND_PERM_RGRP;
    }

    if (groupPerm & NAND_ACCESS_WRITE) {
        perm |= NAND_PERM_WGRP;
    }

    if (otherPerm & NAND_ACCESS_READ) {
        perm |= NAND_PERM_ROTH;
    }

    if (otherPerm & NAND_ACCESS_WRITE) {
        perm |= NAND_PERM_WOTH;
    }

    *out = perm;
}

u8 ogws_compose_perm(u32 owner, u32 group, u32 other) {
    u8 perm;
    nandComposePerm(&perm, owner, group, other);
    return perm;
}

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

// src/revolution/NAND/nand.c, lines 498-500
typedef int32_t BOOL;
static BOOL nandInspectPermission(u8 perm) {
    return perm & NAND_PERM_RUSR;
}

u32 ogws_inspect_permission(u8 perm) {
    return nandInspectPermission(perm);
}

// include/revolution/NAND/nand.h, lines 90-100 (RSPE01_01 layout)
typedef int32_t s32;
typedef struct NANDFileInfo {
    s32 fd;                     // at 0x0
    s32 tempFd;                 // at 0x4
    char openPath[FS_MAX_PATH]; // at 0x8
    char tempPath[FS_MAX_PATH]; // at 0x48
    u8 access;                  // at 0x88
    u8 stage; // at 0x89
    u8 mark;  // at 0x8A
} NANDFileInfo;

// Only the descriptor and mark are updated on a normal open. A successful
// close only publishes the mark. Do not touch the paths or safe-file state.
typedef struct {
    s32 fd;
    u32 markOffset, mark;
} FileStatus;

FileStatus ogws_file_status(s32 result, u32 opening) {
    NANDFileInfo file = {0};
    NANDFileInfo* info = &file;
    FileStatus update;

    // src/revolution/NAND/NANDOpenClose.c, lines 60-61 and 133
    if (opening) {
        info->fd = result;
        info->mark = 1;
    } else {
        info->mark = 2;
    }

    update.fd = info->fd;
    update.markOffset = offsetof(NANDFileInfo, mark);
    update.mark = info->mark;
    return update;
}

// src/revolution/FS/fs.c, lines 67-71
// For ISFS_Rename
typedef struct FSRenameIoctl {
    char from[FS_MAX_PATH]; // at 0x0
    char to[FS_MAX_PATH];   // at 0x40
} FSRenameIoctl;

// Return the SDK's field order for ISFS_GetAttr (lines 494-499).
// The E1 caller can point an output back into the response. Decode each
// field after the preceding output store instead of copying the whole reply.
typedef struct {
    u32 attrCommand, attrSize, pathSize, renameCommand, renameSize;
    u32 ownerId, groupId, attr, ownerPerm, groupPerm, otherPerm;
} FsLayout;

FsLayout ogws_fs_layout(void) {
    const FsLayout layout = {
        FS_IOCTL_GET_ATTR, sizeof(FSFileIoctl), FS_MAX_PATH,
        FS_IOCTL_RENAME_PATH, sizeof(FSRenameIoctl),
        offsetof(FSFileIoctl, ownerId), offsetof(FSFileIoctl, groupId),
        offsetof(FSFileIoctl, attr), offsetof(FSFileIoctl, ownerPerm),
        offsetof(FSFileIoctl, groupPerm), offsetof(FSFileIoctl, otherPerm)
    };
    return layout;
}

// Project each field separately. A resumed request may only have access to
// the current field, and guest addresses must never become C pointers.
typedef struct {
    u32 fd, originalFd, original, temporary, access, stage, mark;
} SafeFile;

SafeFile ogws_safe_file(u32 base) {
    const SafeFile file = {
        base + offsetof(NANDFileInfo, fd), base + offsetof(NANDFileInfo, tempFd),
        base + offsetof(NANDFileInfo, openPath), base + offsetof(NANDFileInfo, tempPath),
        base + offsetof(NANDFileInfo, access), base + offsetof(NANDFileInfo, stage),
        base + offsetof(NANDFileInfo, mark)
    };
    return file;
}

// include/revolution/NAND/nand.h, lines 10-11, 137-138 and 147-157.
// Wii wchar_t is always 16 bits, including on hosts with 32-bit wchar_t.
#define NAND_BANNER_TITLE_MAX 32
#define NAND_BANNER_ICON_MAX_FRAME 8
#define NAND_BANNER_TEXTURE_SIZE 0x6000
#define NAND_BANNER_ICON_SIZE 0x1200

typedef struct NANDBanner {
    u32 magic;                                  // at 0x0
    u32 flags;                                  // at 0x4
    u16 iconSpeed;                              // at 0x8
    u8 reserved[0x20 - 0xA];                    // at 0xA
    u16     title[NAND_BANNER_TITLE_MAX];       // at 0x20
    u16     subtitle[NAND_BANNER_TITLE_MAX];    // at 0x60
    u8 bannerTexture[NAND_BANNER_TEXTURE_SIZE]; // at 0xA0
    u8 iconTexture[NAND_BANNER_ICON_SIZE]
                  [NAND_BANNER_ICON_MAX_FRAME]; // at 0x60A0
} NANDBanner;

// NANDCore.c, NANDInitBanner. Use the big-endian value of 'WIBN' on all
// hosts. Send the clearing and title copies through the existing RAM API.
#define NAND_BANNER_MAGIC 0x5749424eu
typedef struct {
    u32 size, magic, flags, title, subtitle, count;
} Banner;

Banner ogws_banner(u32 flags) {
    const Banner result = {
        sizeof(NANDBanner), NAND_BANNER_MAGIC, flags,
        offsetof(NANDBanner, title), offsetof(NANDBanner, subtitle),
        NAND_BANNER_TITLE_MAX
    };
    return result;
}
