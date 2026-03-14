# swc-plugin-transform-webpack-context

> Webpack Context SWC Plugin

This SWC plugin provides a transform from `require.context` / `import.meta.webpackContext` to a dummy. (Useful for unit testing with `@swc/jest`)

## Installation

```sh
npm install --save-dev @swc/core swc-plugin-transform-webpack-context
```

Then update your `.swcrc` file like below:

```json
{
  "jsc": {
    "experimental": {
      "plugins": [
        [
          "swc-plugin-transform-webpack-context",
          {}
        ]
      ]
    }
  }
}
```

## Note

This transform is hugely inspired by [babel-plugin-transform-require-context](https://github.com/asapach/babel-plugin-transform-require-context).
