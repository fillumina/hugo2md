#!/bin/bash

# Hugo to Markdown Project Converter
# This script converts a Hugo project structure to a simple Markdown project
# with /docs and /images directories

set -e  # Exit on error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}=== Hugo to Markdown Project Converter ===${NC}"

# Check if hugo-to-markdown converter is available
if ! command -v hugo2md &> /dev/null; then
    echo -e "${RED}Error: hugo-to-markdown not found in PATH${NC}"
    echo "Please ensure the hugo-to-markdown binary is installed and in your PATH"
    exit 1
fi

# Create output directories
echo -e "${GREEN}Creating output directories...${NC}"
mkdir -p output/docs
mkdir -p output/images

# Copy and merge images from multiple sources
echo -e "${GREEN}Copying images...${NC}"

if [ -d "static/images" ]; then
    echo "  - Copying from static/images/"
    cp -r static/images/* output/images/ 2>/dev/null || true
fi

if [ -d "assets/images" ]; then
    echo "  - Copying from assets/images/"
    cp -r assets/images/* output/images/ 2>/dev/null || true
fi

if [ -d "resources/_gen/images" ]; then
    echo "  - Copying from resources/_gen/images/"
    cp -r resources/_gen/images/* output/images/ 2>/dev/null || true
fi

# Convert all markdown files from content/docs, preserving directory structure
echo -e "${GREEN}Converting markdown files...${NC}"

if [ ! -d "content/docs" ]; then
    echo -e "${RED}Error: content/docs directory not found${NC}"
    exit 1
fi

# Find all .md files in content/docs (excluding _index.md files)
find content/docs -name "*.md" ! -name "_index.md" | while read -r file; do
    # Get relative path from content/docs
    rel_path="${file#content/docs/}"

    # Create subdirectories in output/docs if needed
    output_dir="output/docs/$(dirname "$rel_path")"
    mkdir -p "$output_dir"

    output_file="output/docs/$rel_path"

    echo "  - Converting: $rel_path"

    # Convert the file
    hugo2md "$file" "$output_file"
done

# Fix internal links and image paths in all converted markdown files
echo -e "${GREEN}Fixing links and image paths...${NC}"

find output/docs -name "*.md" | while read -r file; do
    if [ -f "$file" ]; then
        # Calculate depth (number of subdirectories from output/docs)
        rel_path="${file#output/docs/}"
        depth=$(echo "$rel_path" | grep -o "/" | wc -l)

        # Build relative path to images based on depth
        if [ "$depth" -eq 0 ]; then
            # File is directly in docs/ -> ../images/
            img_prefix="../images/"
        else
            # File is in subdirectory -> need more ../
            img_prefix=""
            for ((i=0; i<=depth; i++)); do
                img_prefix="../$img_prefix"
            done
            img_prefix="${img_prefix}images/"
        fi

        echo "  - Fixing paths in: $rel_path (depth: $depth, prefix: $img_prefix)"

        # Fix image paths - replace images/ or /images/ with correct relative path
        sed -i "s|!\[\([^]]*\)](images/|![\1]($img_prefix|g" "$file"
        sed -i "s|!\[\([^]]*\)](\/images\/|![\1]($img_prefix|g" "$file"

        # Remove /docs/ prefix from markdown links
        sed -i 's|](\/docs\/|](|g' "$file"
        sed -i 's|](/docs/|](|g' "$file"
    fi
done

# Create a simple README for the output
echo -e "${GREEN}Creating README...${NC}"

cat > output/README.md << 'EOF'
# Markdown Documentation

This directory contains the converted documentation from the Hugo project.

## Structure

- `/docs` - All markdown documentation files (with original directory structure)
- `/images` - All images referenced in the documentation

## Usage

You can view these markdown files with any markdown reader or editor. All internal links between documents and image references have been updated to work with the new structure using relative paths.

## Generated Files

EOF

# Count files and add to README
doc_count=$(find output/docs -name "*.md" | wc -l)
img_count=$(find output/images -type f 2>/dev/null | wc -l)

cat >> output/README.md << EOF
- Total documents: $doc_count
- Total images: $img_count

Generated on: $(date)
EOF

# Create an index of all documents
echo -e "${GREEN}Creating document index...${NC}"

cat > output/docs/INDEX.md << 'EOF'
# Document Index

This file contains a list of all available documents organized by directory.

EOF

# List all documents organized by directory
find output/docs -type d | sort | while read -r dir; do
    if [ "$dir" != "output/docs" ]; then
        rel_dir="${dir#output/docs/}"
        echo "## $rel_dir" >> output/docs/INDEX.md
        echo "" >> output/docs/INDEX.md
    else
        echo "## Root Documents" >> output/docs/INDEX.md
        echo "" >> output/docs/INDEX.md
    fi

    find "$dir" -maxdepth 1 -name "*.md" ! -name "INDEX.md" | sort | while read -r file; do
        filename=$(basename "$file")
        rel_file="${file#output/docs/}"
        echo "- [$filename]($rel_file)" >> output/docs/INDEX.md
    done
    echo "" >> output/docs/INDEX.md
done

# Summary
echo ""
echo -e "${GREEN}=== Conversion Complete ===${NC}"
echo -e "Output directory: ${YELLOW}./output${NC}"
echo -e "Documents: ${YELLOW}$doc_count files in ./output/docs${NC}"
echo -e "Images: ${YELLOW}$img_count files in ./output/images${NC}"
echo ""
echo -e "${GREEN}Next steps:${NC}"
echo "  1. Review the converted files in ./output"
echo "  2. Check that all links work correctly"
echo "  3. Verify that images are properly referenced with relative paths"
echo ""
