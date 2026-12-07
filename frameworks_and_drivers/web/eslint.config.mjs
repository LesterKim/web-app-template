import parser from "@typescript-eslint/parser";
import sonarjs from "eslint-plugin-sonarjs";

export default [{
  files: ["assets/**/*.ts"],
  languageOptions: { parser },
  plugins: { sonarjs },
  rules: { "sonarjs/cognitive-complexity": ["error", 12] },
}];
