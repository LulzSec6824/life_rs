// Include the font data
#include "../src/gui/font_ubuntu.h"

// Define the necessary raylib types without including raylib.h
typedef struct
{
    unsigned int id; // OpenGL texture id
    int width;       // Texture base width
    int height;      // Texture base height
    int mipmaps;     // Mipmap levels count
    int format;      // Data format (PixelFormat)
} Texture2D;

typedef struct
{
    void *data;  // Image raw data
    int width;   // Image base width
    int height;  // Image base height
    int mipmaps; // Mipmap levels count
    int format;  // Data format (PixelFormat)
} Image;

typedef struct
{
    int baseSize;      // Base size (default chars height)
    int glyphCount;    // Number of glyph characters
    int glyphPadding;  // Padding around the glyph characters
    Texture2D texture; // Texture atlas containing the glyphs
    void *recs;        // Rectangles in texture for the glyphs
    void *glyphs;      // Glyphs info data
} Font;

// Define the necessary raylib functions
#define PIXELFORMAT_UNCOMPRESSED_GRAYSCALE 1

// Forward declarations of raylib functions we need
extern unsigned char *DecompressData(const unsigned char *compData, int compDataSize, int *dataSize);
extern Texture2D LoadTextureFromImage(Image image);
extern void UnloadImage(Image image);

// Function to load embedded font
Font LoadEmbeddedFont(void)
{
    Font font = {0};

    // Create a new font from embedded data
    font.baseSize = 64;
    font.glyphCount = 95;
    font.glyphPadding = 4;

    // Load texture from memory using the decompressed data
    int fontDataSize = 0;
    unsigned char *data = DecompressData(fontData_FontUbuntu, COMPRESSED_DATA_SIZE_FONT_FONTUBUNTU, &fontDataSize);
    Image imFont = {.data = data, .width = 1024, .height = 512, .mipmaps = 1, .format = PIXELFORMAT_UNCOMPRESSED_GRAYSCALE};
    font.texture = LoadTextureFromImage(imFont);
    UnloadImage(imFont);

    // Assign glyph recs and info data directly
    font.recs = fontRecs_FontUbuntu;
    font.glyphs = fontGlyphs_FontUbuntu;

    return font;
}