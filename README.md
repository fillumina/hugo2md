# Hugo2Md

Convertes [Hugo](https://gohugo.io/) projects into plain markdown files.

Plain markdown files are more manageable and can be easily edited.

*Hint:* I recommend using [MarkText](https://github.com/marktext/marktext), a truly wonderful free program for various systems to browse and edit markdown files.

The conversion is targeted toward a specific type of hugo projects made by [RantAI](https://github.com/RantAI-dev) and might not be generalized.:

## Shell script

The `convert_hugo_to_markdown.sh` shell script creates a new `output` directory inside the current Hugo project and copies there all files in `\content\docs` and `\assets\images`. It substitutes the HTML tags with the corresponding markdown syntax and adjusts the image links in the documents so that they can point to the right directories.

### NOTE

The script presumes to have the program `hugo2md` available in the path. Use:

```bash
cargo install --path .
```

from the project directory.

## AI Disclaimer

This project was done using Claude Sonnet 4.5 code assistant in a [Perplexity](https://www.perplexity.ai) web session with several rounds of improvements and some manual corrections.
