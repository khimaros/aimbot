---
license: apache-2.0
language:
- multilingual
- zh
- en
- ja
- ko
- es
pipeline_tag: text-to-audio
tags:
- music
- art
---

> 🎵 **Try HeartMuLa online — no GPU or setup needed:** [heartmula.com](https://heartmula.com/?utm_source=huggingface&utm_medium=model_card&utm_campaign=heartmula_oss_3b_top)
> Make songs from lyrics, create covers and remixes, and edit any passage of a song in MuLa Studio. Free daily credits.

**Online tools from the HeartMuLa team** (free to try, nothing to install):
- [Change song lyrics and keep the original voice](https://heartmula.com/change-song-lyrics)
- [AI cover song generator](https://heartmula.com/ai-cover-song-generator)
- [Add vocals to an instrumental](https://heartmula.com/add-vocals-to-instrumental)
- [Add music to your vocals](https://heartmula.com/add-music-to-vocals)
- [Online song editor](https://heartmula.com/ai-song-editor)



## Model Details

### Model Description

HeartMuLa-oss-3B is an open-source (Apache 2.0) 3B-parameter music language model by MuLa Labs that generates full songs with vocals from lyrics and style tags, in many languages. You can run it locally with [heartlib](https://github.com/HeartMuLa/heartlib), or use HeartMuLa free online at [heartmula.com](https://heartmula.com) with no GPU and nothing to install. The website also lets you change the lyrics of an existing song, rewrite a single line and make covers.

- **Developed by:** MuLa Labs
- **License:** [Apache 2.0]

### Model Sources

<!-- Provide the basic links for the model. -->

- **Github Repo:** https://github.com/HeartMuLa/heartlib
- **Paper:** https://arxiv.org/abs/2601.10547
- **Website:** [heartmula.com](https://heartmula.com/?utm_source=huggingface&utm_medium=model_card&utm_campaign=heartmula_oss_3b_website)
- **Demo:** https://heartmula.github.io/
- **HeartMuLa-oss-3B:** https://huggingface.co/HeartMuLa/HeartMuLa-oss-3B
- **HeartCodec-oss:** https://huggingface.co/HeartMuLa/HeartCodec-oss
- **HeartTranscriptor-oss:** https://huggingface.co/HeartMuLa/HeartTranscriptor-oss


## Get Started

Check our github repo https://github.com/HeartMuLa/heartlib for a quickstart and local deployment of HeartMuLa.

## Citation

<!-- If there is a paper or blog post introducing the model, the APA and Bibtex information for that should go in this section. -->
If you find HeartMuLa useful, please cite:

```bibtex
@misc{yang2026heartmulafamilyopensourced,
      title={HeartMuLa: A Family of Open Sourced Music Foundation Models}, 
      author={Dongchao Yang and Yuxin Xie and Yuguo Yin and Zheyu Wang and Xiaoyu Yi and Gongxi Zhu and Xiaolong Weng and Zihan Xiong and Yingzhe Ma and Dading Cong and Jingliang Liu and Zihang Huang and Jinghan Ru and Rongjie Huang and Haoran Wan and Peixu Wang and Kuoxi Yu and Helin Wang and Liming Liang and Xianwei Zhuang and Yuanyuan Wang and Haohan Guo and Junjie Cao and Zeqian Ju and Songxiang Liu and Yuewen Cao and Heming Weng and Yuexian Zou},
      year={2026},
      eprint={2601.10547},
      archivePrefix={arXiv},
      primaryClass={cs.SD},
      url={https://arxiv.org/abs/2601.10547}, 
}
```


## Contact
If you are interested in HeartMuLa, feel free to reach us at contact@mulalabs.ai